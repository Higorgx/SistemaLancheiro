// Prova RNF-16: com vendas pendentes, a mudanca de versao dos arquivos nao recarrega a pagina;
// com a fila vazia, applyUpdate() recarrega e a pagina passa a usar a versao nova.
//
// Uso:
//   PW_CORE=/caminho/node_modules/playwright-core BROWSER=/snap/bin/brave node e2e/version-update.test.cjs
//
// Simula um deploy alterando public/build/manifest.json (o servidor usa o hash desse arquivo como
// versao do Inertia) e reiniciando o servidor. O arquivo original e restaurado no final.
'use strict';

const { spawn } = require('node:child_process');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const http = require('node:http');

const { chromium } = require(process.env.PW_CORE || 'playwright-core');

const ROOT = path.resolve(__dirname, '..');
const BASE = process.env.BASE_URL || 'http://localhost:8000';
const BROWSER = process.env.BROWSER || '/snap/bin/brave';
const SERVER_BIN = path.join(ROOT, 'target/debug/laravel-rust-prova');
const VITE_MANIFEST = path.join(ROOT, 'public/build/manifest.json');

function log(step, detail = '') {
    console.log(`[${new Date().toISOString()}] ${step}${detail ? ' ' + detail : ''}`);
}

function ping() {
    return new Promise((resolve) => {
        const req = http.get(BASE + '/', (res) => {
            res.resume();
            resolve(true);
        });
        req.on('error', () => resolve(false));
        req.setTimeout(1000, () => {
            req.destroy();
            resolve(false);
        });
    });
}

async function waitFor(fn, wanted, timeoutMs) {
    const end = Date.now() + timeoutMs;
    while (Date.now() < end) {
        if ((await fn()) === wanted) return true;
        await new Promise((r) => setTimeout(r, 200));
    }
    return false;
}

async function startServer() {
    if (await ping()) throw new Error(`${BASE} ja responde: pare o servidor antes do teste`);
    const server = spawn(SERVER_BIN, [], { cwd: ROOT, stdio: ['ignore', 'ignore', 'pipe'] });
    server.stderr.on('data', () => {});
    if (!(await waitFor(ping, true, 30000))) throw new Error('servidor nao subiu');
    return server;
}

async function stopServer(server) {
    server.kill('SIGTERM');
    if (!(await waitFor(ping, false, 10000))) {
        server.kill('SIGKILL');
        await waitFor(ping, false, 5000);
    }
}

const pageVersion = (page) =>
    page.evaluate(() => JSON.parse(document.querySelector('script[data-page="app"]').textContent).version);

async function main() {
    const original = fs.readFileSync(VITE_MANIFEST);
    const profile = fs.mkdtempSync(path.join(os.homedir(), 'snap/brave/common/pw-ver-'));
    let server = await startServer();
    const context = await chromium.launchPersistentContext(profile, { executablePath: BROWSER, headless: true });
    const page = context.pages()[0] || (await context.newPage());
    page.on('pageerror', (e) => log('pageerror', e.message));

    let ok = false;
    try {
        await page.goto(BASE + '/', { waitUntil: 'load' });
        await page.evaluate(() => navigator.serviceWorker.ready);
        await page.reload({ waitUntil: 'load' });
        const v1 = await pageVersion(page);
        log('1. pagina controlada', `controller=${await page.evaluate(() => !!navigator.serviceWorker.controller)} versao=${v1}`);

        await page.evaluate(() => {
            window.marcador = 'pagina-antiga';
            window.lancheiroPwa.setPendingSalesCheck(() => true);
        });
        log('2. vendas pendentes simuladas', 'hasPendingSales=true');

        await stopServer(server);
        fs.writeFileSync(VITE_MANIFEST, Buffer.concat([original, Buffer.from('\n')]));
        server = await startServer();
        log('3. deploy simulado', 'manifest.json alterado e servidor reiniciado');

        const conflict = page.waitForResponse((r) => r.status() === 409);
        await page.evaluate(() => window.lancheiroPwa.router.reload());
        const r409 = await conflict;
        log('4. visita Inertia', `status=${r409.status()} x-inertia-location=${r409.headers()['x-inertia-location']} x-inertia-version=${r409.headers()['x-inertia-version']}`);
        await page.waitForTimeout(2000);
        const held = await page.evaluate(() => ({ marcador: window.marcador, updateAvailable: window.lancheiroPwa.isUpdateAvailable() }));
        log('5. depois de 2 s com vendas pendentes', JSON.stringify(held));
        if (held.marcador !== 'pagina-antiga' || !held.updateAvailable) throw new Error('recarregou com vendas pendentes');

        const blocked = await page.evaluate(() => window.lancheiroPwa.applyUpdate());
        log('6. applyUpdate() com vendas pendentes', `aplicou=${blocked}`);
        if (blocked) throw new Error('applyUpdate aplicou com vendas pendentes');

        await page.evaluate(() => window.lancheiroPwa.setPendingSalesCheck(() => false));
        const navigated = page.waitForEvent('load');
        await page.evaluate(() => window.lancheiroPwa.applyUpdate());
        await navigated;
        const after = { marcador: await page.evaluate(() => window.marcador ?? null), versao: await pageVersion(page) };
        log('7. applyUpdate() com fila vazia', JSON.stringify(after));
        if (after.marcador !== null || after.versao === v1) throw new Error('nao recarregou para a versao nova');
        ok = true;
    } catch (e) {
        log('FALHA', e.message.split('\n')[0]);
    } finally {
        await context.close();
        if (server) await stopServer(server);
        fs.writeFileSync(VITE_MANIFEST, original);
        fs.rmSync(profile, { recursive: true, force: true });
    }
    log(ok ? 'RESULTADO: PASSOU' : 'RESULTADO: FALHOU');
    process.exit(ok ? 0 : 1);
}

main().catch((e) => {
    console.error(e);
    process.exit(2);
});

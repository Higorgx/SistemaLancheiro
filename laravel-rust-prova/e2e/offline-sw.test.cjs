// Prova D-07: depois de um primeiro acesso online, a rota "/" recarrega com o servidor desligado.
//
// Uso:
//   PW_CORE=/caminho/node_modules/playwright-core BROWSER=/snap/bin/brave node e2e/offline-sw.test.cjs
//
// O teste sobe o binario do servidor, abre a pagina, espera o service worker ativo, recarrega online,
// confirma navigator.serviceWorker.controller, derruba o servidor, recarrega e confere o conteudo.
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

async function main() {
    const profile = fs.mkdtempSync(path.join(os.homedir(), 'snap/brave/common/pw-sw-'));
    let server = await startServer();
    log('servidor ligado', BASE);

    const context = await chromium.launchPersistentContext(profile, {
        executablePath: BROWSER,
        headless: true,
        args: ['--no-first-run', '--disable-brave-update'],
    });
    const page = context.pages()[0] || (await context.newPage());
    page.on('pageerror', (e) => log('pageerror', e.message));
    page.on('console', (m) => m.type() === 'error' && log('console.error', m.text()));

    let ok = false;
    try {
        await page.goto(BASE + '/', { waitUntil: 'load' });
        log('1. pagina aberta online', `controller=${await page.evaluate(() => !!navigator.serviceWorker.controller)}`);

        const reg = await page.evaluate(async () => {
            const r = await Promise.race([
                navigator.serviceWorker.ready,
                new Promise((_, rej) => setTimeout(() => rej(new Error('service worker nao ficou ativo em 15 s')), 15000)),
            ]);
            if (r.active.state !== 'activated') {
                await new Promise((res) => r.active.addEventListener('statechange', () => r.active.state === 'activated' && res()));
            }
            return { scope: r.scope, state: r.active && r.active.state, script: r.active && r.active.scriptURL };
        });
        log('2. service worker ativo', JSON.stringify(reg));

        await page.reload({ waitUntil: 'load' });
        const controller = await page.evaluate(() => navigator.serviceWorker.controller && navigator.serviceWorker.controller.scriptURL);
        log('3. recarregado online', `controller=${controller}`);
        if (!controller) throw new Error('pagina nao controlada pelo service worker');

        const caches = await page.evaluate(async () => {
            const out = {};
            for (const name of await caches.keys()) {
                const c = await caches.open(name);
                out[name] = (await c.keys()).map((r) => new URL(r.url).pathname).filter((p) => !p.startsWith('/build/assets/') || p.endsWith('.js'));
            }
            return out;
        });
        log('4. caches', JSON.stringify(caches));

        await stopServer(server);
        server = null;
        log('5. servidor desligado', `ping=${await ping()}`);

        const response = await page.reload({ waitUntil: 'load', timeout: 15000 });
        log('6. recarregado offline', `status=${response && response.status()} fromServiceWorker=${response && response.fromServiceWorker()} url=${page.url()}`);

        const content = await page.evaluate(() => {
            const data = document.querySelector('script[data-page="app"]');
            const app = document.getElementById('app');
            return {
                component: data ? JSON.parse(data.textContent).component : null,
                appChildren: app ? app.childElementCount : 0,
                footerVisible: !!document.querySelector('#app footer'),
            };
        });
        log('7. conteudo offline', JSON.stringify(content));
        if (content.component !== 'Welcome' || !content.footerVisible) throw new Error('conteudo nao apareceu offline');
        ok = true;
    } catch (e) {
        log('FALHA', e.message.split('\n')[0]);
    } finally {
        await context.close();
        if (server) await stopServer(server);
        fs.rmSync(profile, { recursive: true, force: true });
    }
    log(ok ? 'RESULTADO: PASSOU' : 'RESULTADO: FALHOU');
    process.exit(ok ? 0 : 1);
}

main().catch((e) => {
    console.error(e);
    process.exit(2);
});

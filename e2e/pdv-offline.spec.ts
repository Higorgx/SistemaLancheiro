import { readFileSync } from 'node:fs';

import { expect, test } from './base';

import { SENHA, USUARIOS } from './ajuda';
import { basePropria, desligar, ligar } from './servidor';

test('o build gera manifesto, ícone e /sw.js com escopo /', async ({ page }) => {
    await page.goto('/login');
    const manifesto = await page.evaluate(async () => {
        const link = document.querySelector<HTMLLinkElement>('link[rel="manifest"]');
        return link
            ? ((await (await fetch(link.href)).json()) as { start_url: string; scope: string; icons: unknown[] })
            : null;
    });
    expect(manifesto).toMatchObject({ start_url: '/pdv', scope: '/' });
    expect(manifesto?.icons.length).toBeGreaterThan(0);

    const sw = await page.request.get('/sw.js');
    expect(sw.ok()).toBe(true);
    expect(sw.headers()['content-type']).toContain('javascript');
    expect(readFileSync('public/sw.js', 'utf8')).toContain('paginas-html');

    const escopo = await page.evaluate(async () => (await navigator.serviceWorker.ready).scope);
    expect(escopo).toBe(`${new URL(page.url()).origin}/`);
});

test('depois do primeiro acesso, o PDV recarrega com o servidor desligado e o resto não', async ({ page }) => {
    test.setTimeout(240_000);
    const servidor = await ligar();
    try {
        await page.goto(`${basePropria()}/login`);
        await page.getByLabel('E-mail').fill(USUARIOS.vendedorZe);
        await page.getByLabel('Senha').fill(SENHA);
        await page.getByRole('button', { name: 'Entrar' }).click();
        await expect(page).toHaveURL(`${basePropria()}/`);

        await page.goto(`${basePropria()}/pdv`);
        await page.evaluate(() => navigator.serviceWorker.ready);
        await page.reload();
        expect(await page.evaluate(() => navigator.serviceWorker.controller !== null)).toBe(true);
        await expect(page.getByRole('banner', { name: 'Trilho' })).toContainText('Lancheria do Zé');
        // O painel também é aberto por navegação completa com o worker no controle: se ele passasse
        // a guardar toda navegação, o painel estaria no cache e o fim do teste falharia.
        await page.goto(`${basePropria()}/`);
        expect(await page.evaluate(() => navigator.serviceWorker.controller !== null)).toBe(true);
        await page.goto(`${basePropria()}/pdv`);

        await desligar(servidor);

        const recarga = await page.reload();
        expect(recarga?.fromServiceWorker()).toBe(true);
        await expect(page.getByRole('banner', { name: 'Trilho' })).toContainText('Lancheria do Zé');
        await expect(page.getByRole('button', { name: /Receber/ })).toBeVisible();

        // Só o PDV fica guardado: o painel não abre sem servidor e leva ao PDV guardado.
        await page.goto(`${basePropria()}/`);
        await expect(page).toHaveURL(/\/pdv$/);
        await expect(page.getByRole('heading', { level: 1, name: 'Painel' })).toHaveCount(0);
    } finally {
        if (servidor.exitCode === null && !servidor.killed) await desligar(servidor);
    }
});

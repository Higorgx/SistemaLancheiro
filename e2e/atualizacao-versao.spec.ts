import { readFileSync, writeFileSync } from 'node:fs';

import { expect, test, type Page } from '@playwright/test';

import { SENHA, USUARIOS } from './ajuda';
import { BASE_PROPRIA, desligar, ligar } from './servidor';

const MANIFESTO_VITE = 'public/build/manifest.json';

const versao = (page: Page) =>
    page.evaluate(
        () =>
            (JSON.parse(document.querySelector('script[data-page="app"]')!.textContent!) as { version: string })
                .version,
    );

// Grava direto na fila local do aparelho, como o PDV fará ao registrar uma venda sem internet.
const gravarVendaPendente = (page: Page) =>
    page.evaluate(
        () =>
            new Promise<void>((resolver, rejeitar) => {
                const pedido = indexedDB.open('lancheiro', 1);
                pedido.onsuccess = () => {
                    const transacao = pedido.result.transaction('eventos', 'readwrite');
                    transacao.objectStore('eventos').put({
                        id: crypto.randomUUID(),
                        tipo: 'venda_registrada',
                        estado: 'pendente',
                        criado_em: new Date().toISOString(),
                        dados: {},
                    });
                    transacao.oncomplete = () => resolver();
                    transacao.onerror = () => rejeitar(transacao.error);
                };
                pedido.onerror = () => rejeitar(pedido.error);
            }),
    );

const esvaziarFila = (page: Page) =>
    page.evaluate(
        () =>
            new Promise<void>((resolver, rejeitar) => {
                const pedido = indexedDB.open('lancheiro', 1);
                pedido.onsuccess = () => {
                    const transacao = pedido.result.transaction('eventos', 'readwrite');
                    transacao.objectStore('eventos').clear();
                    transacao.oncomplete = () => resolver();
                    transacao.onerror = () => rejeitar(transacao.error);
                };
                pedido.onerror = () => rejeitar(pedido.error);
            }),
    );

test('com venda pendente a versão nova espera; com a fila vazia ela entra', async ({ page }) => {
    test.setTimeout(300_000);
    const original = readFileSync(MANIFESTO_VITE);
    let servidor = await ligar();
    try {
        await page.goto(`${BASE_PROPRIA}/login`);
        await page.getByLabel('E-mail').fill(USUARIOS.vendedorZe);
        await page.getByLabel('Senha').fill(SENHA);
        await page.getByRole('button', { name: 'Entrar' }).click();
        await expect(page).toHaveURL(`${BASE_PROPRIA}/`);

        await page.goto(`${BASE_PROPRIA}/pdv`);
        await page.evaluate(() => navigator.serviceWorker.ready);
        await gravarVendaPendente(page);
        await expect(page.getByRole('banner', { name: 'Trilho' })).toContainText('1 venda a sincronizar');
        await page.goto(`${BASE_PROPRIA}/`);
        // Espera a carga adiada do Painel: uma visita parcial em voo durante o deploy simulado
        // atravessaria o reinício do servidor e tornaria o teste instável.
        await expect(page.getByText('1 venda a sincronizar neste aparelho.')).toBeVisible();
        const antes = await versao(page);
        await page.evaluate(() => {
            (window as unknown as { marcador: string }).marcador = 'pagina-antiga';
        });

        // Deploy simulado: assets novos mudam a versão do Inertia; o servidor reinicia.
        await desligar(servidor);
        writeFileSync(MANIFESTO_VITE, Buffer.concat([original, Buffer.from('\n')]));
        servidor = await ligar();

        const conflito = page.waitForResponse((resposta) => resposta.status() === 409);
        await page
            .getByRole('navigation', { name: 'Menu principal' })
            .getByRole('link', { name: 'PDV', exact: true })
            .click();
        await conflito;

        await expect(page.getByText('Nova versão disponível.')).toBeVisible();
        await page.waitForTimeout(1500);
        expect(await page.evaluate(() => (window as unknown as { marcador?: string }).marcador)).toBe('pagina-antiga');

        await page.getByRole('button', { name: 'Atualizar agora' }).click();
        await expect(page.getByText('Ainda há vendas a sincronizar.')).toBeVisible();
        expect(await page.evaluate(() => (window as unknown as { marcador?: string }).marcador)).toBe('pagina-antiga');

        await esvaziarFila(page);
        const recarregou = page.waitForEvent('load');
        await page.getByRole('button', { name: 'Atualizar agora' }).click();
        await recarregou;

        expect(await page.evaluate(() => (window as unknown as { marcador?: string }).marcador)).toBeUndefined();
        expect(await versao(page)).not.toBe(antes);
    } finally {
        writeFileSync(MANIFESTO_VITE, original);
        await desligar(servidor);
    }
});

import { copyFileSync, mkdirSync, readdirSync, readFileSync, symlinkSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';

import { expect, test, type Page } from './base';

import { SENHA, USUARIOS, gravarPendente } from './ajuda';
import { basePropria, desligar, ligar } from './servidor';

/**
 * Raiz só deste teste (APP_BASE_PATH do servidor próprio): links para o projeto, menos o manifesto do
 * Vite, que é uma cópia. O deploy simulado muda só a cópia; o manifesto de verdade, lido pelos
 * servidores dos outros processos, fica intacto.
 */
function raizPropria(pasta: string): { raiz: string; manifesto: string } {
    const espelhar = (origem: string, destino: string, copiar: string) => {
        mkdirSync(destino, { recursive: true });
        for (const nome of readdirSync(origem)) {
            // Sem public/hot: com o Vite de desenvolvimento ligado, ele desviaria os assets do teste.
            if (nome === copiar.split('/')[0] || nome === 'hot') continue;
            symlinkSync(resolve(origem, nome), join(destino, nome));
        }
    };
    espelhar('.', pasta, 'public');
    espelhar('public', join(pasta, 'public'), 'build');
    espelhar('public/build', join(pasta, 'public/build'), 'manifest.json');
    const manifesto = join(pasta, 'public/build/manifest.json');
    copyFileSync('public/build/manifest.json', manifesto);
    return { raiz: resolve(pasta), manifesto };
}

const versao = (page: Page) =>
    page.evaluate(
        () =>
            (JSON.parse(document.querySelector('script[data-page="app"]')!.textContent!) as { version: string })
                .version,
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
    const { raiz, manifesto } = raizPropria(test.info().outputPath('raiz'));
    const original = readFileSync(manifesto);
    let servidor = await ligar({ APP_BASE_PATH: raiz });
    try {
        await page.goto(`${basePropria()}/login`);
        await page.getByLabel('E-mail').fill(USUARIOS.vendedorZe);
        await page.getByLabel('Senha').fill(SENHA);
        await page.getByRole('button', { name: 'Entrar' }).click();
        await expect(page).toHaveURL(`${basePropria()}/`);

        await page.goto(`${basePropria()}/pdv`);
        await page.evaluate(() => navigator.serviceWorker.ready);
        // O envio da fila falha neste teste: a venda continua pendente com o servidor no ar.
        await page.route('**/sync/eventos', (rota) => rota.abort());
        await gravarPendente(page);
        await expect(page.getByRole('banner', { name: 'Trilho' })).toContainText('1 venda a sincronizar');
        await page.goto(`${basePropria()}/`);
        // Espera a carga adiada do Painel: uma visita parcial em voo durante o deploy simulado
        // atravessaria o reinício do servidor e tornaria o teste instável.
        await expect(page.getByText('1 venda a sincronizar neste aparelho.')).toBeVisible();
        const antes = await versao(page);
        await page.evaluate(() => {
            (window as unknown as { marcador: string }).marcador = 'pagina-antiga';
        });

        // Deploy simulado: assets novos mudam a versão do Inertia; o servidor reinicia.
        await desligar(servidor);
        writeFileSync(manifesto, Buffer.concat([original, Buffer.from('\n')]));
        servidor = await ligar({ APP_BASE_PATH: raiz });

        const conflito = page.waitForResponse((resposta) => resposta.status() === 409);
        await page
            .getByRole('navigation', { name: 'Menu principal' })
            .getByRole('link', { name: 'PDV', exact: true })
            .click();
        await conflito;

        await expect(page.getByText('Nova versão disponível.')).toBeVisible();
        // Outra visita recebe outro 409 e continua adiada: a página antiga segue no ar.
        const outroConflito = page.waitForResponse((resposta) => resposta.status() === 409);
        await page.getByRole('navigation', { name: 'Menu principal' }).getByRole('link', { name: 'Painel' }).click();
        await outroConflito;
        await expect(page.getByText('Nova versão disponível.')).toBeVisible();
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
        await desligar(servidor);
    }
});

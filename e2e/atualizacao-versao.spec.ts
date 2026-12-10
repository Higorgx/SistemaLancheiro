import { copyFileSync, mkdirSync, readdirSync, readFileSync, symlinkSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';

import { expect, test, type Page } from './base';

import { gravarPendente, lojaPropria, receberEmDinheiro } from './ajuda';
import { basePropria, desligar, ligar } from './servidor';

// Cada teste tem a própria loja (e o próprio servidor, quando desliga): rodam em paralelo.
test.describe.configure({ mode: 'parallel' });

/**
 * Raiz só deste teste (APP_BASE_PATH do servidor próprio): links para o projeto, menos o manifesto do
 * Vite e o service worker, que são cópias. O deploy simulado muda só as cópias; os arquivos de
 * verdade, lidos pelos servidores dos outros processos, ficam intactos.
 */
function raizPropria(pasta: string): { raiz: string; manifesto: string; trabalhador: string } {
    const espelhar = (origem: string, destino: string, pular: string[]) => {
        mkdirSync(destino, { recursive: true });
        for (const nome of readdirSync(origem)) {
            // Sem public/hot: com o Vite de desenvolvimento ligado, ele desviaria os assets do teste.
            if (pular.includes(nome) || nome === 'hot') continue;
            symlinkSync(resolve(origem, nome), join(destino, nome));
        }
    };
    espelhar('.', pasta, ['public']);
    espelhar('public', join(pasta, 'public'), ['build', 'sw.js']);
    espelhar('public/build', join(pasta, 'public/build'), ['manifest.json']);
    const manifesto = join(pasta, 'public/build/manifest.json');
    const trabalhador = join(pasta, 'public/sw.js');
    copyFileSync('public/build/manifest.json', manifesto);
    copyFileSync('public/sw.js', trabalhador);
    return { raiz: resolve(pasta), manifesto, trabalhador };
}

const marcar = (page: Page) =>
    page.evaluate(() => {
        (window as unknown as { marcador: string }).marcador = 'pagina-antiga';
    });
const marcador = (page: Page) => page.evaluate(() => (window as unknown as { marcador?: string }).marcador);

/** Loja própria com o caixa aberto no servidor próprio (o aparelho é guardado por endereço). */
async function pdvNoServidorProprio(page: Page) {
    await page.goto(`${basePropria()}/caixa`);
    await page.getByLabel('Valor inicial (R$)').fill('0');
    await page.getByRole('button', { name: 'Abrir caixa' }).click();
    await expect(page.getByRole('region', { name: 'Caixa deste aparelho' })).toBeVisible();
    await page.goto(`${basePropria()}/pdv`);
    await page.evaluate(() => navigator.serviceWorker.ready);
    const produto = page.getByRole('list', { name: 'Produtos' }).getByRole('button', { name: /^Refrigerante lata/ });
    await expect(produto).toBeVisible();
    return produto;
}

/** A venda aparece uma vez em Vendas, paga: nada se perdeu na troca de versão. */
async function vendaGuardada(page: Page, numero: string) {
    await page.goto(`${basePropria()}/vendas`);
    const ultimas = page.getByRole('region', { name: 'Últimas vendas' });
    await expect(ultimas.getByRole('link')).toHaveCount(1);
    await expect(ultimas).toContainText(numero);
    await expect(ultimas).toContainText('Paga');
}

const numeroDoPedido = async (page: Page) => {
    const recebido = page.getByText(/^Pedido .* recebido\./);
    await expect(recebido).toBeVisible();
    return (await recebido.textContent())!.match(/^Pedido (\S+) recebido/)![1];
};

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
    await lojaPropria(page);
    const { raiz, manifesto } = raizPropria(test.info().outputPath('raiz'));
    const original = readFileSync(manifesto);
    let servidor = await ligar({ APP_BASE_PATH: raiz });
    try {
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
        const menu = page.getByRole('navigation', { name: 'Menu principal' });
        await menu.getByRole('button', { name: 'Operação' }).click();
        await menu.getByRole('link', { name: 'PDV', exact: true }).click();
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

test('H63 CA1 e CA2: venda aberta no PDV segura a versão nova; recebida e enviada, Atualizar agora aplica', async ({
    page,
}) => {
    test.setTimeout(300_000);
    await lojaPropria(page);
    const { raiz, manifesto } = raizPropria(test.info().outputPath('raiz'));
    const original = readFileSync(manifesto);
    let servidor = await ligar({ APP_BASE_PATH: raiz });
    try {
        const produto = await pdvNoServidorProprio(page);
        // CA1: venda aberta, com item lançado e ainda não recebido; a fila está vazia.
        await produto.click();
        await expect(page.getByRole('button', { name: 'F9 Receber R$ 7,00' })).toBeVisible();
        await expect(
            page.getByRole('banner', { name: 'Trilho' }).getByText('0 vendas a sincronizar', { exact: true }),
        ).toBeVisible();
        const antes = await versao(page);
        await marcar(page);

        // Deploy simulado: assets novos mudam a versão do Inertia; o servidor reinicia.
        await desligar(servidor);
        writeFileSync(manifesto, Buffer.concat([original, Buffer.from('\n')]));
        servidor = await ligar({ APP_BASE_PATH: raiz });

        // Uma visita com a versão antiga recebe 409; com a venda aberta, a página não recarrega.
        const conflito = page.waitForResponse((resposta) => resposta.status() === 409);
        await page.getByRole('button', { name: 'Menu', exact: true }).click();
        await page
            .getByRole('navigation', { name: 'Menu principal' })
            .getByRole('link', { name: 'Caixa', exact: true })
            .click();
        await conflito;
        await expect(page.getByText('Nova versão disponível.')).toBeVisible();
        expect(await marcador(page)).toBe('pagina-antiga');
        // A visita foi cancelada: o menu segue aberto sobre o PDV, com o pedido intacto embaixo.
        await page.getByRole('dialog', { name: 'Lancheiro' }).getByRole('button', { name: 'Fechar' }).click();
        await expect(page.getByRole('list', { name: 'Itens do pedido' })).toContainText('Refrigerante lata');
        await expect(page.getByRole('button', { name: 'F9 Receber R$ 7,00' })).toBeVisible();

        await page.getByRole('button', { name: 'Atualizar agora' }).click();
        await expect(
            page.getByText(
                'Há uma venda aberta no PDV. A atualização fica para depois que ela for recebida ou cancelada.',
            ),
        ).toBeVisible();
        expect(await marcador(page)).toBe('pagina-antiga');

        // CA2: a venda é recebida e enviada; com a fila vazia, a versão nova entra sem perder a venda.
        await receberEmDinheiro(page, 'R$ 7,00');
        const numero = await numeroDoPedido(page);
        await expect(
            page.getByRole('banner', { name: 'Trilho' }).getByText('0 vendas a sincronizar', { exact: true }),
        ).toBeVisible({
            timeout: 30_000,
        });
        const recarregou = page.waitForEvent('load');
        await page.getByRole('button', { name: 'Atualizar agora' }).click();
        await recarregou;
        expect(await marcador(page)).toBeUndefined();
        expect(await versao(page)).not.toBe(antes);
        await vendaGuardada(page, numero);
    } finally {
        await desligar(servidor);
    }
});

test('H63 CA1 e CA2: venda pendente segura o service worker novo; com a fila vazia, ele assume', async ({ page }) => {
    test.setTimeout(300_000);
    await lojaPropria(page);
    const { raiz, trabalhador } = raizPropria(test.info().outputPath('raiz'));
    const servidor = await ligar({ APP_BASE_PATH: raiz });
    try {
        const produto = await pdvNoServidorProprio(page);
        // O envio da fila falha: a venda recebida fica pendente com o servidor no ar.
        await page.route('**/sync/eventos', (rota) => rota.abort());
        await produto.click();
        await receberEmDinheiro(page, 'R$ 7,00');
        const numero = await numeroDoPedido(page);
        const trilho = page.getByRole('banner', { name: 'Trilho' });
        await expect(trilho).toContainText('1 venda a sincronizar');
        await marcar(page);

        // Deploy de um sw.js novo: ele instala e fica em espera, sem trocar a página.
        writeFileSync(trabalhador, `${readFileSync(trabalhador, 'utf8')}\n// versão nova\n`);
        await page.evaluate(async () => (await navigator.serviceWorker.getRegistration())!.update());
        await expect(page.getByText('Nova versão disponível.')).toBeVisible();
        const emEspera = () =>
            page.evaluate(async () => (await navigator.serviceWorker.getRegistration())!.waiting !== null);
        expect(await emEspera()).toBe(true);

        // CA1: com a venda pendente, "Atualizar agora" recusa; nada recarrega e o novo segue em espera.
        await page.getByRole('button', { name: 'Atualizar agora' }).click();
        await expect(page.getByText('Ainda há vendas a sincronizar.')).toBeVisible();
        expect(await marcador(page)).toBe('pagina-antiga');
        expect(await emEspera()).toBe(true);

        // CA2: a rede volta, a fila sobe; com ela vazia, o novo assume (SKIP_WAITING e controllerchange).
        await page.unroute('**/sync/eventos');
        await expect(trilho.getByText('0 vendas a sincronizar', { exact: true })).toBeVisible({ timeout: 60_000 });
        const recarregou = page.waitForEvent('load');
        await page.getByRole('button', { name: 'Atualizar agora' }).click();
        await recarregou;
        expect(await marcador(page)).toBeUndefined();
        expect(await emEspera()).toBe(false);
        await vendaGuardada(page, numero);
    } finally {
        await desligar(servidor);
    }
});

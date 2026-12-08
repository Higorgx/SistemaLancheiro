// Fase 9: operação com internet instável (RF-23). Loja própria (C-011).

import { expect, test, type Page } from './base';

import { abrirCaixa, lojaPropria, receberEmDinheiro } from './ajuda';

/**
 * Toca no alvo e devolve quantos milissegundos a página levou para mudar o que mostra: do toque
 * (pointerdown) até a primeira mudança no conteúdo da tela, medido dentro do navegador.
 */
async function tempoDeResposta(page: Page, tocar: () => Promise<void>) {
    await page.evaluate(() => {
        const marca = window as unknown as { toque?: number; resposta?: number };
        delete marca.toque;
        delete marca.resposta;
        document.addEventListener('pointerdown', () => (marca.toque = performance.now()), {
            capture: true,
            once: true,
        });
        const observador = new MutationObserver(() => {
            if (marca.toque === undefined) return;
            marca.resposta = performance.now();
            observador.disconnect();
        });
        observador.observe(document.getElementById('conteudo')!, {
            subtree: true,
            childList: true,
            characterData: true,
            attributes: true,
        });
    });
    await tocar();
    await page.waitForFunction(() => (window as unknown as { resposta?: number }).resposta !== undefined);
    return page.evaluate(() => {
        const marca = window as unknown as { toque: number; resposta: number };
        return marca.resposta - marca.toque;
    });
}

test('H59 CA1: com a rede lenta, cada toque no PDV responde na tela em menos de 200 ms', async ({ page, context }) => {
    await lojaPropria(page);
    await abrirCaixa(page);
    await page.goto('/pdv');
    const produto = page.getByRole('list', { name: 'Produtos' }).getByRole('button', { name: /^Refrigerante lata/ });
    await expect(produto).toBeVisible();

    // Rede lenta: 800 ms de latência e 50 KB/s.
    const cdp = await context.newCDPSession(page);
    await cdp.send('Network.enable');
    await cdp.send('Network.emulateNetworkConditions', {
        offline: false,
        latency: 800,
        downloadThroughput: 50 * 1024,
        uploadThroughput: 50 * 1024,
    });

    expect(await tempoDeResposta(page, () => produto.click())).toBeLessThan(200);
    await expect(page.getByRole('button', { name: 'F9 Receber R$ 7,00' })).toBeVisible();

    // Abrir o pagamento confere o estoque pela rede: o PDV avisa na hora que está conferindo.
    const dinheiro = page.getByRole('button', { name: /^F2 Dinheiro/ });
    expect(await tempoDeResposta(page, () => dinheiro.click())).toBeLessThan(200);
    await expect(page.getByRole('region', { name: 'Pagamento' })).toBeVisible({ timeout: 15_000 });

    // Receber grava primeiro no aparelho: a confirmação não espera o servidor.
    const receber = page.getByRole('button', { name: 'F9 Receber R$ 7,00' });
    expect(await tempoDeResposta(page, () => receber.click())).toBeLessThan(200);
    await expect(page.getByText(/^Pedido .* recebido\./)).toBeVisible();
    await expect(page.getByRole('banner', { name: 'Trilho' })).toContainText('0 vendas a sincronizar', {
        timeout: 30_000,
    });
    await cdp.send('Network.emulateNetworkConditions', {
        offline: false,
        latency: 0,
        downloadThroughput: -1,
        uploadThroughput: -1,
    });
});

test('H59 CA2: sem internet, o trilho mostra "Sem internet" e as vendas a sincronizar', async ({ page, context }) => {
    await lojaPropria(page);
    await abrirCaixa(page);
    await page.goto('/pdv');
    const trilho = page.getByRole('banner', { name: 'Trilho' });
    await expect(trilho).toContainText('Online');
    await expect(trilho).toContainText('0 vendas a sincronizar');

    await context.setOffline(true);
    await expect(trilho).toContainText('Sem internet');
    const produto = page.getByRole('list', { name: 'Produtos' }).getByRole('button', { name: /^Refrigerante lata/ });
    for (const vez of [1, 2]) {
        await produto.click();
        await receberEmDinheiro(page, 'R$ 7,00');
        await expect(trilho).toContainText(vez === 1 ? '1 venda a sincronizar' : '2 vendas a sincronizar');
    }

    await context.setOffline(false);
    await expect(trilho).toContainText('Online');
    await expect(trilho).toContainText('0 vendas a sincronizar', { timeout: 15_000 });
});

test('H59 CA3: sem internet, abrir e fechar caixa, cancelar, estornar e reabrir ficam desativados com o motivo', async ({
    page,
    context,
}) => {
    await lojaPropria(page);
    await page.goto('/caixa');
    await context.setOffline(true);
    await expect(page.getByText('Sem internet: o caixa só abre com conexão.')).toBeVisible();
    await expect(page.getByRole('button', { name: 'Abrir caixa' })).toBeDisabled();
    await context.setOffline(false);

    await abrirCaixa(page);
    await context.setOffline(true);
    const fechar = page.getByRole('form', { name: 'Fechar caixa' });
    await expect(fechar.getByText('Sem internet: o caixa só fecha com conexão.')).toBeVisible();
    await expect(fechar.getByRole('button', { name: 'Fechar caixa' })).toBeDisabled();
    await context.setOffline(false);
    await expect(fechar.getByText('Sem internet: o caixa só fecha com conexão.')).toHaveCount(0);

    await page.goto('/pdv');
    await page
        .getByRole('list', { name: 'Produtos' })
        .getByRole('button', { name: /^Refrigerante lata/ })
        .click();
    await receberEmDinheiro(page, 'R$ 7,00');
    await expect(page.getByRole('banner', { name: 'Trilho' })).toContainText('0 vendas a sincronizar');
    await page.goto('/vendas');
    await page.getByRole('region', { name: 'Últimas vendas' }).getByRole('link').first().click();
    const venda = page.getByRole('region', { name: /^Venda / });
    await expect(venda).toContainText('Paga');

    await context.setOffline(true);
    for (const [botao, painel, confirmar] of [
        ['Cancelar venda', 'Cancelar a venda', 'Cancelar venda'],
        ['Estornar', 'Estornar a venda', 'Estornar venda'],
        ['Reabrir', 'Reabrir a venda', 'Reabrir venda'],
    ] as const) {
        await venda.getByRole('button', { name: botao, exact: true }).click();
        const correcao = page.getByRole('region', { name: painel });
        await expect(correcao.getByText('Sem internet: a correção só vale com conexão.')).toBeVisible();
        await expect(correcao.getByRole('button', { name: confirmar })).toBeDisabled();
        await correcao.getByRole('button', { name: 'Voltar' }).click();
    }
    await context.setOffline(false);
});

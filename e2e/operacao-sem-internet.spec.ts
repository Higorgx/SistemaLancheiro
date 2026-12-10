// Fase 9: operação com internet instável (RF-23). Loja própria (C-011).

import { expect, test, type Page } from './base';

import { abrirCaixa, lojaPropria, receberEmDinheiro, sessaoDaPagina } from './ajuda';
import { basePropria, desligar, ligar } from './servidor';

// Cada teste tem a própria loja (e o próprio servidor, quando desliga): rodam em paralelo.
test.describe.configure({ mode: 'parallel' });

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
    await expect(
        page.getByRole('banner', { name: 'Trilho' }).getByText('0 vendas a sincronizar', { exact: true }),
    ).toBeVisible({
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
    await expect(trilho.getByText('0 vendas a sincronizar', { exact: true })).toBeVisible();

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
    await expect(trilho.getByText('0 vendas a sincronizar', { exact: true })).toBeVisible({ timeout: 15_000 });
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

    // H115 CA2: no PDV também, com o motivo.
    await page.goto('/pdv');
    const abrirAqui = page.getByRole('form', { name: 'Abrir o caixa' });
    await expect(abrirAqui).toBeVisible();
    await context.setOffline(true);
    await expect(abrirAqui.getByText('Sem internet: o caixa só abre com conexão.')).toBeVisible();
    await expect(abrirAqui.getByRole('button', { name: 'Abrir caixa' })).toBeDisabled();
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
    await expect(
        page.getByRole('banner', { name: 'Trilho' }).getByText('0 vendas a sincronizar', { exact: true }),
    ).toBeVisible({ timeout: 15_000 });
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

/** Espera a fila desta pessoa esvaziar: o trilho mostra exatamente "0 vendas a sincronizar". */
async function filaVazia(page: Page) {
    await expect(
        page.getByRole('banner', { name: 'Trilho' }).getByText('0 vendas a sincronizar', { exact: true }),
    ).toBeVisible({ timeout: 30_000 });
}

/** Grava `quantos` eventos pendentes desta pessoa na fila do aparelho, criados há `horas` horas. */
async function encherFila(page: Page, quantos: number, horas = 0) {
    const sessao = await sessaoDaPagina(page);
    await page.evaluate(
        ({ sessao, quantos, horas }) =>
            new Promise<void>((resolver, rejeitar) => {
                const pedido = indexedDB.open('lancheiro', 1);
                pedido.onsuccess = () => {
                    const transacao = pedido.result.transaction('eventos', 'readwrite');
                    const criado = new Date(Date.now() - horas * 3_600_000).toISOString();
                    const aparelho = crypto.randomUUID().slice(0, 4).toUpperCase();
                    for (let indice = 0; indice < quantos; indice++) {
                        transacao.objectStore('eventos').put({
                            id: crypto.randomUUID(),
                            ...sessao,
                            tipo: 'evento_de_teste',
                            aparelho,
                            sequencia: indice + 1,
                            estado: 'pendente',
                            criado_em: criado,
                            dados: {},
                        });
                    }
                    transacao.oncomplete = () => resolver();
                    transacao.onerror = () => rejeitar(transacao.error);
                };
                pedido.onerror = () => rejeitar(pedido.error);
            }),
        { sessao, quantos, horas },
    );
}

test('H60 CA1: aviso a 80% do limite de eventos pendentes ou de horas sem sincronizar', async ({ page, context }) => {
    await lojaPropria(page);
    await abrirCaixa(page);
    await page.goto('/pdv');
    await expect(page.getByRole('list', { name: 'Produtos' })).toBeVisible();
    await context.setOffline(true);
    const aviso = page.getByRole('status').filter({ hasText: 'Perto do limite sem sincronizar.' });

    // 399 eventos: ainda abaixo de 80% de 500.
    await encherFila(page, 399);
    await expect(page.getByRole('banner', { name: 'Trilho' })).toContainText('399 vendas a sincronizar');
    await expect(aviso).toHaveCount(0);
    await encherFila(page, 1);
    await expect(aviso).toContainText('400 de 500 eventos a sincronizar');
    await expect(page.getByRole('button', { name: /^F9 Receber/ })).toBeVisible();

    // Horas: o evento mais antigo com 9 h (abaixo de 80% de 12 h) não avisa por tempo; com 10 h, avisa.
    await context.setOffline(false);
    await filaVazia(page);
    await expect(aviso).toHaveCount(0);
    await context.setOffline(true);
    await encherFila(page, 1, 9);
    await expect(page.getByRole('banner', { name: 'Trilho' })).toContainText('1 venda a sincronizar');
    await expect(aviso).toHaveCount(0);
    await encherFila(page, 1, 10);
    await expect(aviso).toContainText('2 de 500 eventos a sincronizar, 10 h de 12 h sem sincronizar.');
    await context.setOffline(false);
    await expect(aviso).toHaveCount(0, { timeout: 15_000 });
});

test('H60 CA2: no limite, novas vendas ficam bloqueadas até sincronizar', async ({ page, context }) => {
    await lojaPropria(page);
    await abrirCaixa(page);
    await page.goto('/pdv');
    const produto = page.getByRole('list', { name: 'Produtos' }).getByRole('button', { name: /^Refrigerante lata/ });
    await expect(produto).toBeVisible();
    await context.setOffline(true);
    const bloqueio = page.getByRole('alert').filter({ hasText: 'Limite sem sincronizar atingido' });
    const receber = page.getByRole('button', { name: 'F9 Receber R$ 7,00' });

    // 500 eventos pendentes: o PDV não vende.
    await encherFila(page, 500);
    await expect(bloqueio).toContainText('500 de 500 eventos a sincronizar');
    await produto.click();
    await expect(receber).toBeDisabled();
    await page.keyboard.press('F9');
    await expect(page.getByRole('region', { name: 'Pagamento' })).toHaveCount(0);

    // Ao sincronizar, a venda volta.
    await context.setOffline(false);
    await filaVazia(page);
    await expect(bloqueio).toHaveCount(0);
    await receberEmDinheiro(page, 'R$ 7,00');
    await expect(page.getByText(/^Pedido .* recebido\./)).toBeVisible();
    await filaVazia(page);

    // 12 h sem sincronizar também bloqueia, mesmo com um evento só.
    await context.setOffline(true);
    await encherFila(page, 1, 12);
    await expect(bloqueio).toContainText('1 de 500 eventos a sincronizar, 12 h de 12 h sem sincronizar.');
    await produto.click();
    await expect(receber).toBeDisabled();
    await context.setOffline(false);
    await expect(bloqueio).toHaveCount(0, { timeout: 15_000 });
    await expect(receber).toBeEnabled();
});

test('H62: com o servidor desligado, vende, recebe e imprime a comanda; ao voltar, aplica uma vez', async ({
    page,
}) => {
    test.setTimeout(240_000);
    await lojaPropria(page);

    // Programa de impressão pareado pela tela, como a dona faria (H44).
    await page.goto('/impressoras');
    await page.getByLabel('Nome do computador').fill('Caixa 1');
    await page.getByRole('button', { name: 'Gerar código de pareamento' }).click();
    const codigo = (await page
        .getByRole('status')
        .filter({ hasText: 'Código de pareamento' })
        .locator('code')
        .textContent())!;
    const pareamento = await page.request.post('/agente/pareamento', {
        data: { codigo },
        headers: { accept: 'application/json' },
    });
    expect(pareamento.status()).toBe(201);
    const agente = { authorization: `Bearer ${((await pareamento.json()) as { token: string }).token}` };
    await page.reload();
    const segredo = (await page.getByLabel('Segredo da impressão sem internet').textContent())!;
    expect(segredo).toMatch(/^[0-9a-f]{32}$/);

    // O agente deste computador, no endereço local: guarda o que o PDV manda.
    const recebidos: { segredo: string | null; documento: { id: string; tipo: string; conteudo: string } }[] = [];
    await page.route('http://127.0.0.1:9123/imprimir', async (rota) => {
        const cabecalhos = { 'access-control-allow-origin': '*', 'access-control-allow-headers': '*' };
        if (rota.request().method() === 'OPTIONS') return rota.fulfill({ status: 204, headers: cabecalhos });
        recebidos.push({
            segredo: rota.request().headers()['x-lancheiro-segredo'] ?? null,
            documento: rota.request().postDataJSON() as { id: string; tipo: string; conteudo: string },
        });
        await rota.fulfill({ status: 202, headers: cabecalhos, json: { estado: 'impresso' } });
    });

    // O PDV abre num servidor próprio, que o teste desliga (mesmo banco e mesma sessão).
    let servidor = await ligar();
    try {
        // O aparelho é guardado por endereço: o caixa abre neste.
        await page.goto(`${basePropria()}/caixa`);
        await page.getByLabel('Valor inicial (R$)').fill('0');
        await page.getByRole('button', { name: 'Abrir caixa' }).click();
        await expect(page.getByRole('region', { name: 'Caixa deste aparelho' })).toBeVisible();
        await page.goto(`${basePropria()}/pdv`);
        const produto = page
            .getByRole('list', { name: 'Produtos' })
            .getByRole('button', { name: /^Refrigerante lata/ });
        await expect(produto).toBeVisible();
        const trilho = page.getByRole('banner', { name: 'Trilho' });
        await desligar(servidor);

        // CA1: lança, recebe em dinheiro e a comanda sai pelo agente local.
        await produto.click();
        await produto.click();
        await receberEmDinheiro(page, 'R$ 14,00');
        const recebido = page.getByText(/^Pedido .* recebido\./);
        await expect(recebido).toBeVisible();
        const numero = (await recebido.textContent())!.match(/^Pedido (\S+) recebido/)![1];
        await expect(
            page.getByText(`Sem servidor: comanda do pedido ${numero} impressa por este computador.`, { exact: true }),
        ).toBeVisible();
        await expect(trilho).toContainText('1 venda a sincronizar');
        expect(recebidos).toHaveLength(1);
        expect(recebidos[0].segredo).toBe(segredo);
        expect(recebidos[0].documento.tipo).toBe('comanda_cozinha');
        expect(recebidos[0].documento.conteudo).toBe(`COZINHA - Pedido ${numero}\n2x Refrigerante lata`);

        // CA2: o servidor volta e a fila sobe uma vez; a comanda do servidor tem o UUID da que já saiu,
        // e o agente não a imprime de novo.
        servidor = await ligar();
        await expect(trilho.getByText('0 vendas a sincronizar', { exact: true })).toBeVisible({ timeout: 30_000 });
        const fila = (await (await page.request.get('/agente/documentos', { headers: agente })).json()) as {
            id: string;
            tipo: string;
        }[];
        expect(
            fila.filter((documento) => documento.tipo === 'comanda_cozinha').map((documento) => documento.id),
        ).toEqual([recebidos[0].documento.id]);
        await page.goto('/vendas');
        const ultimas = page.getByRole('region', { name: 'Últimas vendas' });
        await expect(ultimas.getByRole('link')).toHaveCount(1);
        await expect(ultimas).toContainText(numero);
        await expect(ultimas).toContainText('Paga');
    } finally {
        if (servidor.exitCode === null && !servidor.killed) await desligar(servidor);
    }
});

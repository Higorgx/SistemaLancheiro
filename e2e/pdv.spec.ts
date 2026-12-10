// Fase 4: PDV de balcão (H31 a H35).

import { expect, test, type Page } from './base';

import { abrirCaixa, entrar, receberEmDinheiro, sessaoDaPagina, USUARIOS } from './ajuda';

test('H31: busca e categorias filtram o catálogo guardado no aparelho; produto simples entra na comanda e indisponível fica desativado', async ({
    page,
    context,
}) => {
    await entrar(page, USUARIOS.vendedorZe);
    await page.goto('/pdv');
    const produtos = page.getByRole('list', { name: 'Produtos' });
    await expect(produtos.getByRole('button', { name: /^X-Salada/ })).toBeVisible();

    // O catálogo fica no aparelho: sem internet, a busca e as categorias continuam filtrando.
    const { loja } = await sessaoDaPagina(page);
    const guardado = await page.evaluate((id) => localStorage.getItem(`lancheiro:catalogo:${id}`), loja);
    expect(JSON.parse(guardado ?? '{}').produtos.length).toBeGreaterThan(0);
    await context.setOffline(true);

    // CA1: a busca por nome procura em todas as categorias, sem acento e sem maiúscula.
    await page.getByLabel('Buscar produto').fill('pudim');
    await expect(produtos.getByRole('button')).toHaveCount(1);
    await expect(produtos.getByRole('button', { name: /^Pudim/ })).toBeVisible();
    await page.getByLabel('Buscar produto').fill('xyz');
    await expect(page.getByText('Nenhum produto encontrado.')).toBeVisible();
    await page.getByLabel('Buscar produto').fill('');

    // CA1: a categoria filtra a grade.
    const categorias = page.getByRole('group', { name: 'Categorias' });
    await categorias.getByRole('button', { name: 'Bebidas' }).click();
    await expect(categorias.getByRole('button', { name: 'Bebidas' })).toHaveAttribute('aria-pressed', 'true');
    await expect(produtos.getByRole('button', { name: /^Refrigerante lata/ })).toBeVisible();
    await expect(produtos.getByRole('button', { name: /^X-Salada/ })).toHaveCount(0);

    // CA2: produto sem opções entra na comanda na hora; tocar de novo soma a quantidade.
    const pedido = page.getByRole('region', { name: 'Pedido em aberto' });
    await produtos.getByRole('button', { name: /^Refrigerante lata/ }).click();
    await expect(pedido.getByRole('listitem').filter({ hasText: 'Refrigerante lata' })).toContainText('R$ 7,00');
    await produtos.getByRole('button', { name: /^Refrigerante lata/ }).click();
    await expect(pedido.getByRole('listitem').filter({ hasText: 'Refrigerante lata' })).toContainText('R$ 14,00');
    await expect(page.getByRole('button', { name: 'F9 Receber R$ 14,00' })).toBeVisible();

    // CA3: indisponível aparece desativado, com o motivo.
    await categorias.getByRole('button', { name: 'Todos' }).click();
    const milkshake = produtos.getByRole('button', { name: /^Milkshake/ });
    await expect(milkshake).toBeDisabled();
    await expect(milkshake).toContainText('Indisponível');

    await pedido.getByRole('button', { name: 'Tirar Refrigerante lata' }).click();
    await expect(pedido.getByText('Nenhum item no pedido.')).toBeVisible();
    await context.setOffline(false);
});

test('H32: opções obrigatórias travam o Adicionar; adicionais, observação e combo aparecem na comanda', async ({
    page,
}) => {
    await entrar(page, USUARIOS.vendedorZe);
    await page.goto('/pdv');
    const produtos = page.getByRole('list', { name: 'Produtos' });
    const pedido = page.getByRole('region', { name: 'Pedido em aberto' });

    // CA1: grupo obrigatório abre o painel ao lado da comanda; "Adicionar" só depois de completar.
    await produtos.getByRole('button', { name: /^X-Salada/ }).click();
    const painel = page.getByRole('region', { name: 'Montar X-Salada' });
    await expect(painel).toBeVisible();
    await expect(pedido).toBeVisible();
    await expect(painel.getByRole('button', { name: 'Adicionar R$ 28,00' })).toBeDisabled();
    await expect(painel.getByText('Falta escolher: Ponto da carne.')).toBeVisible();
    await painel.getByRole('radio', { name: 'Ao ponto' }).check();
    await expect(painel.getByRole('button', { name: 'Adicionar R$ 28,00' })).toBeEnabled();

    // CA2: adicional pago soma; grátis aparece sem valor.
    await painel.getByRole('checkbox', { name: /^Bacon/ }).check();
    await expect(painel.getByRole('checkbox', { name: /^Bacon/ })).toHaveAccessibleName('Bacon + R$ 4,00');
    await painel.getByRole('checkbox', { name: /^Cebola/ }).check();
    await expect(painel.getByRole('checkbox', { name: /^Cebola/ })).toHaveAccessibleName('Cebola');

    // CA3: observação do item vai para a comanda.
    await painel.getByLabel('Observação').fill('sem tomate');
    await painel.getByRole('button', { name: 'Adicionar R$ 32,00' }).click();
    await expect(painel).toBeHidden();
    const salada = pedido.getByRole('listitem').filter({ hasText: 'X-Salada' }).first();
    await expect(salada).toContainText('R$ 32,00');
    await expect(salada).toContainText('Ao ponto');
    await expect(salada.getByRole('listitem').filter({ hasText: 'Bacon' })).toHaveText('+ BaconR$ 4,00');
    await expect(salada.getByRole('listitem').filter({ hasText: 'Cebola' })).toHaveText('Cebola');
    await expect(salada).toContainText('Obs.: sem tomate');

    // CA3: produto sem opções também recebe observação, direto na comanda.
    await produtos.getByRole('button', { name: /^Refrigerante lata/ }).click();
    await pedido.getByRole('button', { name: 'Observação de Refrigerante lata' }).click();
    await pedido.getByRole('textbox', { name: 'Observação de Refrigerante lata' }).fill('bem gelado');
    await page.keyboard.press('Enter');
    await expect(pedido.getByRole('listitem').filter({ hasText: 'Refrigerante lata' }).first()).toContainText(
        'Obs.: bem gelado',
    );

    // CA4: combo mostra o que inclui, pede a escolha e mostra o escolhido.
    await produtos.getByRole('button', { name: /^Combo X-Burger/ }).click();
    const combo = page.getByRole('region', { name: 'Montar Combo X-Burger' });
    await expect(combo).toContainText('Inclui 1 X-Burger, 1 Batata frita.');
    await expect(combo.getByRole('button', { name: 'Adicionar R$ 39,00' })).toBeDisabled();
    await combo.getByRole('radio', { name: /^Suco natural/ }).check();
    await combo.getByRole('button', { name: 'Adicionar R$ 41,00' }).click();
    const linhaCombo = pedido.getByRole('listitem').filter({ hasText: 'Combo X-Burger' }).first();
    await expect(linhaCombo).toContainText('Inclui 1 X-Burger, 1 Batata frita');
    await expect(linhaCombo).toContainText('Suco natural');
    await expect(linhaCombo).toContainText('R$ 41,00');

    await expect(page.getByRole('button', { name: 'F9 Receber R$ 80,00' })).toBeVisible();
});

/** Eventos `venda_criada` guardados na fila local do aparelho. */
const vendasNoAparelho = (page: Page) =>
    page.evaluate(
        () =>
            new Promise<
                { id: string; estado: string; sequencia: number; dados: { numero: string; total_centavos: number } }[]
            >((resolver, rejeitar) => {
                const pedido = indexedDB.open('lancheiro', 1);
                pedido.onsuccess = () => {
                    const todos = pedido.result.transaction('eventos').objectStore('eventos').getAll();
                    todos.onsuccess = () => {
                        pedido.result.close();
                        resolver(todos.result.filter((evento) => evento.tipo === 'venda_criada'));
                    };
                    todos.onerror = () => rejeitar(todos.error);
                };
                pedido.onerror = () => rejeitar(pedido.error);
            }),
    );

test('H33: confirmar grava a venda no aparelho com UUID e número do aparelho, e ela sobe quando há internet', async ({
    page,
    context,
}) => {
    await entrar(page, USUARIOS.vendedorZe);
    await abrirCaixa(page);
    await page.goto('/pdv');
    const produtos = page.getByRole('list', { name: 'Produtos' });
    await expect(produtos.getByRole('button', { name: /^Refrigerante lata/ })).toBeVisible();
    const antes = (await vendasNoAparelho(page)).length;

    // Sem internet: a venda é gravada no aparelho e fica pendente.
    await context.setOffline(true);
    await produtos.getByRole('button', { name: /^Refrigerante lata/ }).click();
    await produtos.getByRole('button', { name: /^Pudim/ }).click();
    await receberEmDinheiro(page, 'R$ 17,00');
    await expect(
        page.getByRole('region', { name: /^Avisos/ }).getByText(/^Pedido [0-9A-F]{4}-\d{4} recebido\.$/),
    ).toBeVisible();
    await expect(
        page.getByRole('region', { name: 'Pedido em aberto' }).getByText('Nenhum item no pedido.'),
    ).toBeVisible();

    const vendas = await vendasNoAparelho(page);
    expect(vendas).toHaveLength(antes + 1);
    const venda = vendas.at(-1)!;
    expect(venda.id).toMatch(/^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/);
    expect(venda.dados.numero).toMatch(new RegExp(`^[0-9A-F]{4}-${String(venda.sequencia).padStart(4, '0')}$`));
    expect(venda.dados.total_centavos).toBe(1700);
    expect(venda.estado).toBe('pendente');
    await expect(page.getByText('1 venda a sincronizar')).toBeVisible();

    // Com a internet de volta, a fila sobe e o servidor confirma.
    await context.setOffline(false);
    await expect
        .poll(async () => (await vendasNoAparelho(page)).find((outra) => outra.id === venda.id)?.estado, {
            timeout: 15_000,
        })
        .toBe('confirmado');
    await expect(page.getByText('0 vendas a sincronizar')).toBeVisible();
});

test('H34, H140 e H141: a cozinha, no tema escuro, mostra os pedidos do mais antigo para o mais novo; "Pronto" tira da fila e pode ser desfeito', async ({
    page,
}) => {
    await entrar(page, USUARIOS.vendedorZe);
    await abrirCaixa(page);
    await page.goto('/pdv');
    const produtos = page.getByRole('list', { name: 'Produtos' });
    const avisos = page.getByRole('region', { name: /^Avisos/ });
    const numeros: string[] = [];

    for (const [produto, observacao] of [
        ['Pudim', 'sem calda'],
        ['Suco natural', ''],
    ]) {
        await produtos.getByRole('button', { name: new RegExp(`^${produto}`) }).click();
        if (observacao) {
            const pedido = page.getByRole('region', { name: 'Pedido em aberto' });
            await pedido.getByRole('button', { name: `Observação de ${produto}` }).click();
            await pedido.getByRole('textbox', { name: `Observação de ${produto}` }).fill(observacao);
            await page.keyboard.press('Enter');
        }
        await receberEmDinheiro(page);
        const aviso = avisos.getByText(/^Pedido [0-9A-F]{4}-\d{4} recebido\.$/).last();
        await expect(aviso).toBeVisible();
        numeros.push((await aviso.textContent())!.match(/[0-9A-F]{4}-\d{4}/)![0]);
        await avisos.getByRole('button', { name: 'Dispensar aviso' }).last().click();
    }
    await expect(page.getByText('0 vendas a sincronizar')).toBeVisible({ timeout: 15_000 });

    await page.goto('/cozinha');
    const area = page.locator('[data-tema="escuro"]').filter({ has: page.getByRole('heading', { name: 'Cozinha' }) });
    expect(await area.evaluate((elemento) => getComputedStyle(elemento).backgroundColor)).toBe('rgb(15, 22, 29)');
    const fila = page.getByRole('list', { name: 'Fila da cozinha' });
    const primeiro = fila.getByRole('region', { name: `Pedido ${numeros[0]}` });
    const segundo = fila.getByRole('region', { name: `Pedido ${numeros[1]}` });
    await expect(primeiro).toContainText('1 Pudim');
    await expect(primeiro).toContainText('Obs.: sem calda');
    await expect(segundo).toContainText('1 Suco natural');

    // O mais antigo vem antes (à esquerda).
    const ordem = await fila.getByRole('region').evaluateAll((pedidos) => pedidos.map((pedido) => pedido.ariaLabel));
    expect(ordem.indexOf(`Pedido ${numeros[0]}`)).toBeLessThan(ordem.indexOf(`Pedido ${numeros[1]}`));

    await primeiro.getByRole('button', { name: 'Pronto' }).click();
    await expect(primeiro).toBeHidden();
    await expect(segundo).toBeVisible();

    // H141: o painel de senha da TV mostra o pronto e o que ainda está sendo preparado.
    await page.goto('/senhas');
    await expect(page.getByRole('region', { name: 'Pronto, pode retirar' })).toContainText(numeros[0]);
    await expect(page.getByRole('region', { name: 'Preparando' })).toContainText(numeros[1]);
    await expect(page.getByRole('region', { name: 'Preparando' })).not.toContainText(numeros[0]);
    await page.goto('/cozinha');

    // H140: pronto por engano volta para a fila, no mesmo lugar.
    const sairam = page.getByRole('region', { name: 'Acabaram de sair' });
    await sairam.getByRole('button', { name: `Voltar o pedido ${numeros[0]} para a fila` }).click();
    await expect(primeiro).toBeVisible();
    await expect(sairam).toHaveCount(0);
    const deNovo = await fila.getByRole('region').evaluateAll((pedidos) => pedidos.map((pedido) => pedido.ariaLabel));
    expect(deNovo.indexOf(`Pedido ${numeros[0]}`)).toBeLessThan(deNovo.indexOf(`Pedido ${numeros[1]}`));
});

/** O dono liga ou desliga "Disponível para venda" de um produto pela tela de produto. */
async function disponibilidade(dono: Page, produto: string, disponivel: boolean) {
    await dono.goto('/produtos');
    await dono
        .getByRole('region', { name: 'Produtos por categoria' })
        .getByRole('link', { name: new RegExp(`^${produto}`) })
        .click();
    const caixa = dono.getByLabel('Disponível para venda');
    if ((await caixa.isChecked()) === disponivel) return;
    await caixa.setChecked(disponivel);
    await dono.getByRole('button', { name: 'Salvar produto' }).click();
    await expect(dono.getByRole('button', { name: 'Salvar produto' })).toBeDisabled();
}

test('H35 CA1: produto que fica indisponível depois de carregado não entra, e o pedido aberto continua', async ({
    page,
    browser,
}) => {
    test.setTimeout(90_000);
    await page.clock.install();
    await entrar(page, USUARIOS.vendedorZe);
    await abrirCaixa(page);
    await page.goto('/pdv');
    const produtos = page.getByRole('list', { name: 'Produtos' });
    const pedido = page.getByRole('region', { name: 'Pedido em aberto' });
    await produtos.getByRole('button', { name: /^Refrigerante lata/ }).click();
    await produtos.getByRole('button', { name: /^Onion rings/ }).click();

    const contexto = await browser.newContext();
    const dono = await contexto.newPage();
    await entrar(dono, USUARIOS.proprietarioZe);
    await disponibilidade(dono, 'Onion rings', false);

    try {
        // O PDV relê o catálogo a cada 30 s.
        await page.clock.fastForward(31_000);
        const onion = produtos.getByRole('button', { name: /^Onion rings/ });
        await expect(onion).toBeDisabled();
        await expect(onion).toContainText('Indisponível');

        // O pedido continua; o item que ficou indisponível é marcado e não deixa receber.
        const linhaOnion = pedido.getByRole('listitem').filter({ hasText: 'Onion rings' }).first();
        await expect(linhaOnion).toContainText('Indisponível');
        await expect(pedido.getByRole('listitem').filter({ hasText: 'Refrigerante lata' }).first()).toBeVisible();
        await expect(pedido.getByRole('alert')).toHaveText('Tire os itens indisponíveis para receber.');
        await expect(page.getByRole('button', { name: /^F9 Receber/ })).toBeDisabled();

        await pedido.getByRole('button', { name: 'Tirar Onion rings' }).click();
        await receberEmDinheiro(page, 'R$ 7,00');
        await expect(
            page.getByRole('region', { name: /^Avisos/ }).getByText(/^Pedido [0-9A-F]{4}-\d{4} recebido\.$/),
        ).toBeVisible();
    } finally {
        await disponibilidade(dono, 'Onion rings', true);
        await contexto.close();
    }
});

test('H35 CA2: venda simples em menos de 10 s e venda típica em menos de 20 s', async ({ page }) => {
    await entrar(page, USUARIOS.vendedorZe);
    await abrirCaixa(page);
    await page.goto('/pdv');
    const produtos = page.getByRole('list', { name: 'Produtos' });
    const confirmado = page.getByRole('region', { name: /^Avisos/ }).getByText(/^Pedido [0-9A-F]{4}-\d{4} recebido\.$/);
    await expect(produtos.getByRole('button', { name: /^Refrigerante lata/ })).toBeVisible();

    // Simples: 1 item sem adicional, do primeiro toque até o pedido confirmado.
    let inicio = Date.now();
    await produtos.getByRole('button', { name: /^Refrigerante lata/ }).click();
    await receberEmDinheiro(page, 'R$ 7,00');
    await expect(confirmado.last()).toBeVisible();
    const simples = Date.now() - inicio;
    expect(simples).toBeLessThan(10_000);
    await page
        .getByRole('region', { name: /^Avisos/ })
        .getByRole('button', { name: 'Dispensar aviso' })
        .click();

    // Típica: 3 itens, um com opção obrigatória e adicional pago.
    inicio = Date.now();
    await produtos.getByRole('button', { name: /^X-Salada/ }).click();
    const painel = page.getByRole('region', { name: 'Montar X-Salada' });
    await painel.getByRole('radio', { name: 'Ao ponto' }).check();
    await painel.getByRole('checkbox', { name: /^Bacon/ }).check();
    await painel.getByRole('button', { name: 'Adicionar R$ 32,00' }).click();
    await produtos.getByRole('button', { name: /^Batata frita/ }).click();
    await produtos.getByRole('button', { name: /^Refrigerante lata/ }).click();
    await receberEmDinheiro(page, 'R$ 61,00');
    await expect(confirmado.last()).toBeVisible();
    const tipica = Date.now() - inicio;
    expect(tipica).toBeLessThan(20_000);

    test.info().annotations.push({ type: 'tempo', description: `simples ${simples} ms, típica ${tipica} ms` });
    console.log(`H35 CA2: venda simples ${simples} ms, venda típica ${tipica} ms`);
});

test('H104: busca com Enter, quantidade, F9 no cartão, troco ao vivo, Esc e desfazer o cancelamento', async ({
    page,
}) => {
    await entrar(page, USUARIOS.gerenteZe);
    await abrirCaixa(page);
    await page.goto('/pdv');
    const busca = page.getByLabel('Buscar produto');
    const pedido = page.getByRole('region', { name: 'Pedido em aberto' });
    const refri = pedido.getByRole('listitem').filter({ hasText: 'Refrigerante lata' });

    // CA1: Enter na busca coloca o primeiro produto e limpa a busca.
    await busca.fill('refri');
    await busca.press('Enter');
    await expect(refri).toContainText('R$ 7,00');
    await expect(busca).toHaveValue('');

    // CA2: quantidade pelos botões de mais e menos, sem tirar a linha.
    await pedido.getByRole('button', { name: 'Uma unidade a mais de Refrigerante lata' }).click();
    await expect(refri).toContainText('R$ 14,00');
    await expect(pedido.getByRole('button', { name: 'Uma unidade a menos de Refrigerante lata' })).toBeEnabled();
    await pedido.getByRole('button', { name: 'Uma unidade a menos de Refrigerante lata' }).click();
    await expect(refri).toContainText('R$ 7,00');
    await expect(pedido.getByRole('button', { name: 'Uma unidade a menos de Refrigerante lata' })).toBeDisabled();

    // CA3: no cartão, o F9 lança o valor do campo e conclui; o número do pedido fica na comanda.
    await page.keyboard.press('F3');
    await expect(page.getByLabel('Valor no cartão (R$)')).toHaveValue('7,00');
    await page.keyboard.press('F9');
    await expect(page.getByText(/^Pedido .* recebido\.$/)).toBeVisible();
    await expect(pedido.getByRole('status').filter({ hasText: /^Pedido [0-9A-F]{4}-\d{4}$/ })).toBeVisible();

    // CA4: o troco aparece enquanto o operador digita; Esc volta aos produtos com o foco na busca.
    await busca.fill('pudim');
    await busca.press('Enter');
    await page.keyboard.press('F2');
    const recebido = page.getByLabel('Valor recebido em dinheiro (R$)');
    await recebido.fill('50');
    await expect(page.getByRole('region', { name: 'Pagamento' })).toContainText('Troco: R$ 40,00');
    await page.keyboard.press('Escape');
    await expect(page.getByRole('region', { name: 'Pagamento' })).toHaveCount(0);
    await expect(busca).toBeFocused();

    // CA5: cancelar limpa o pedido e pode ser desfeito.
    await page.getByRole('button', { name: 'Cancelar pedido' }).click();
    await expect(pedido.getByText('Nenhum item no pedido.')).toBeVisible();
    await pedido.getByRole('button', { name: 'Desfazer o cancelamento' }).click();
    await expect(pedido.getByRole('listitem').filter({ hasText: 'Pudim' })).toContainText('R$ 10,00');
});

test('H109: pedido novo chega destacado na cozinha, com o som ligado, a saída e a espera', async ({
    page,
    context,
}) => {
    await entrar(page, USUARIOS.gerenteZe);
    await abrirCaixa(page);
    const cozinha = await context.newPage();
    await cozinha.goto('/cozinha');
    const som = cozinha.getByRole('button', { name: 'Ligar o som de pedido novo' });
    await som.click();
    await expect(cozinha.getByRole('button', { name: 'Som de pedido novo ligado' })).toHaveAttribute(
        'aria-pressed',
        'true',
    );

    await page.goto('/pdv');
    await page.getByLabel('Buscar produto').fill('pudim');
    await page.getByLabel('Buscar produto').press('Enter');
    await receberEmDinheiro(page);
    const aviso = page.getByText(/^Pedido [0-9A-F]{4}-\d{4} recebido\.$/);
    const numero = (await aviso.textContent())!.match(/[0-9A-F]{4}-\d{4}/)![0];

    const fila = cozinha.getByRole('list', { name: 'Fila da cozinha' });
    const pedido = fila
        .getByRole('listitem')
        .filter({ has: cozinha.getByRole('region', { name: `Pedido ${numero}` }) });
    await expect(pedido).toHaveAttribute('data-novo', 'true', { timeout: 20_000 });
    await expect(pedido).toContainText('Balcão');
    await expect(pedido).toContainText('agora');
    await expect(pedido).not.toHaveAttribute('data-novo', { timeout: 12_000 });
});

test('H143: no celular o rodapé do PDV é uma linha que abre a comanda e o pagamento; no computador nada muda', async ({
    page,
}) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await entrar(page, USUARIOS.vendedorZe);
    await abrirCaixa(page);
    await page.goto('/pdv');
    const rodape = page.locator('footer');
    const resumo = rodape.getByRole('button', { name: /itens? · Receber/ });
    await expect(resumo).toHaveText('0 itens · Receber R$ 0,00');
    await expect(resumo).toBeDisabled();
    await expect(rodape.getByRole('button', { name: /Dinheiro/ })).toHaveCount(0);

    const produtos = page.getByRole('list', { name: 'Produtos' });
    await produtos.getByRole('button', { name: /^Pudim/ }).click();
    await produtos.getByRole('button', { name: /^Pudim/ }).click();
    await expect(resumo).toHaveText(/^2 itens · Receber R\$ \d+,\d{2}$/);
    const rodapeFechado = (await rodape.boundingBox())!.height;
    expect(rodapeFechado).toBeLessThan(120);

    await resumo.click();
    await expect(page.getByRole('region', { name: 'Pedido em aberto' })).toBeInViewport();
    await expect(rodape.getByRole('button', { name: /Dinheiro/ })).toBeVisible();
    await receberEmDinheiro(page);
    await expect(page.getByText(/^Pedido .* recebido\./)).toBeVisible();
    await expect(resumo).toHaveText('0 itens · Receber R$ 0,00');

    // No computador, os botões de sempre.
    await page.setViewportSize({ width: 1280, height: 800 });
    await expect(resumo).toHaveCount(0);
    await expect(rodape.getByRole('button', { name: 'F2 Dinheiro' })).toBeVisible();
});

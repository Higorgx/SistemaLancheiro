// Fase 5: caixa (H36 em diante).

import { expect, test } from './base';

import { abrirCaixa, entrar, USUARIOS } from './ajuda';

test('H36: abre o caixa deste aparelho com o valor inicial; sem internet não abre', async ({ page, context }) => {
    await entrar(page, USUARIOS.gerenteZe);
    await page.goto('/caixa');
    const aparelho = await page.evaluate(() => localStorage.getItem('lancheiro:aparelho'));
    expect(aparelho).toMatch(/^[0-9A-F]{4}$/);

    await context.setOffline(true);
    await expect(page.getByText('Sem internet: o caixa só abre com conexão.')).toBeVisible();
    await expect(page.getByRole('button', { name: 'Abrir caixa' })).toBeDisabled();
    await context.setOffline(false);

    await page.getByLabel('Valor inicial (R$)').fill('150,50');
    await page.getByRole('button', { name: 'Abrir caixa' }).click();
    const caixa = page.getByRole('region', { name: 'Caixa deste aparelho' });
    await expect(caixa).toContainText('Aberto por Ana Souza');
    await expect(caixa).toContainText('R$ 150,50');
    await expect(page.getByRole('banner', { name: 'Trilho' })).toContainText(`Lancheria do Zé, caixa ${aparelho}`);

    // Mesmo aparelho, segunda abertura: a tela já não oferece abrir.
    await page.reload();
    await expect(page.getByRole('button', { name: 'Abrir caixa' })).toHaveCount(0);
});

test('H37: sangria sem internet fica no aparelho e sobe quando a conexão volta; suprimento exige motivo', async ({
    page,
    context,
}) => {
    await entrar(page, USUARIOS.gerenteZe);
    await page.goto('/caixa');
    if (await page.getByRole('button', { name: 'Abrir caixa' }).isVisible()) {
        await page.getByLabel('Valor inicial (R$)').fill('100,00');
        await page.getByRole('button', { name: 'Abrir caixa' }).click();
    }
    const formulario = page.getByRole('form', { name: 'Sangria ou suprimento' });
    await expect(formulario).toBeVisible();

    await context.setOffline(true);
    await formulario.getByLabel('Valor (R$)').fill('50,00');
    await formulario.getByLabel('Motivo').fill('Depósito no banco');
    await formulario.getByRole('button', { name: 'Registrar sangria' }).click();
    await expect(page.getByRole('region', { name: /^Avisos/ })).toContainText('Sangria de R$ 50,00 registrada.');
    await expect(page.getByRole('banner', { name: 'Trilho' })).toContainText('1 venda a sincronizar');

    await context.setOffline(false);
    const lista = page.getByRole('region', { name: 'Movimentos deste caixa' });
    await expect(lista).toContainText('Sangria de R$ 50,00: Depósito no banco (Ana Souza');
    await expect(page.getByRole('banner', { name: 'Trilho' })).toContainText('0 vendas a sincronizar');

    // Sem motivo não registra.
    await formulario.getByLabel('Suprimento').check();
    await formulario.getByLabel('Valor (R$)').fill('20,00');
    await formulario.getByRole('button', { name: 'Registrar suprimento' }).click();
    await expect(formulario.getByText('Informe o motivo.')).toBeVisible();
});

test('H38 e H115: recebe pelo teclado em cartão e dinheiro, mostra o troco; sem caixa aberto não recebe e abre ali mesmo', async ({
    page,
}) => {
    await entrar(page, USUARIOS.gerenteZe);
    await page.goto('/pdv');
    const produtos = page.getByRole('list', { name: 'Produtos' });
    const pedido = page.getByRole('region', { name: 'Pedido em aberto' });

    // Sem caixa aberto neste aparelho, o pedido não é recebido.
    await produtos.getByRole('button', { name: /^Refrigerante lata/ }).click();
    await expect(pedido.getByRole('alert')).toHaveText('Abra o caixa deste aparelho para receber.');
    await expect(page.getByRole('button', { name: /^F9 Receber/ })).toBeDisabled();

    // H115: o caixa abre ali mesmo e o pedido montado continua.
    const abrirAqui = page.getByRole('form', { name: 'Abrir o caixa' });
    await abrirAqui.getByLabel('Valor inicial (R$)').fill('0');
    await abrirAqui.getByRole('button', { name: 'Abrir caixa' }).click();
    await expect(abrirAqui).toHaveCount(0);
    await expect(page).toHaveURL(/\/pdv$/);
    await expect(pedido.getByRole('listitem').filter({ hasText: 'Refrigerante lata' })).toBeVisible();
    await produtos.getByRole('button', { name: /^Pudim/ }).click();
    await expect(page.getByRole('button', { name: 'F9 Receber R$ 17,00' })).toBeEnabled();

    // F3: parte no cartão de crédito, digitada no teclado numérico. O pedido fica pendente com o que falta.
    await page.keyboard.press('F3');
    const pagamento = page.getByRole('region', { name: 'Pagamento' });
    await expect(pagamento.getByRole('button', { name: 'F3 Cartão' })).toHaveAttribute('aria-pressed', 'true');
    await pagamento.getByRole('radio', { name: 'Crédito' }).check();
    await pagamento.getByLabel('Bandeira').selectOption('Elo');
    const valorNoCartao = pagamento.getByLabel('Valor no cartão (R$)');
    await valorNoCartao.fill('');
    await valorNoCartao.pressSequentially('10,00');
    await valorNoCartao.press('Enter');
    await expect(pagamento.getByRole('list', { name: 'Partes do pagamento' })).toContainText('Cartão de crédito Elo');
    await expect(pagamento).toContainText('FaltaR$ 7,00');

    // F2: dinheiro; o cliente entrega 20,00 e o F9 conclui com o troco.
    await page.keyboard.press('F2');
    const recebido = pagamento.getByLabel('Valor recebido em dinheiro (R$)');
    await expect(recebido).toHaveValue('7,00');
    await recebido.fill('');
    await recebido.pressSequentially('20');
    await page.keyboard.press('F9');
    await expect(
        page
            .getByRole('region', { name: /^Avisos/ })
            .getByText(/^Pedido [0-9A-F]{4}-\d{4} recebido\. Troco: R\$ 13,00\.$/),
    ).toBeVisible();
    await expect(pedido.getByText('Nenhum item no pedido.')).toBeVisible();
    await expect(page.getByRole('banner', { name: 'Trilho' })).toContainText('0 vendas a sincronizar', {
        timeout: 15_000,
    });

    // O servidor aceitou a venda e o pagamento.
    const estados = await page.evaluate(
        () =>
            new Promise<string[]>((resolver) => {
                const banco = indexedDB.open('lancheiro', 1);
                banco.onsuccess = () => {
                    const todos = banco.result.transaction('eventos').objectStore('eventos').getAll();
                    todos.onsuccess = () => {
                        banco.result.close();
                        resolver(
                            todos.result
                                .filter((evento) => ['venda_criada', 'pagamento_registrado'].includes(evento.tipo))
                                .map((evento) => `${evento.tipo}:${evento.estado}`),
                        );
                    };
                };
            }),
    );
    expect(estados.sort()).toEqual(['pagamento_registrado:confirmado', 'venda_criada:confirmado']);
});

test('H39: fecha o caixa com o conferido por forma e a diferença; com fila no aparelho não fecha', async ({
    page,
    context,
}) => {
    await entrar(page, USUARIOS.gerenteZe);
    await abrirCaixa(page);
    const fechar = page.getByRole('form', { name: 'Fechar caixa' });
    const botao = fechar.getByRole('button', { name: 'Fechar caixa' });

    // Suprimento sem internet fica na fila: o caixa não fecha até ela esvaziar.
    await context.setOffline(true);
    const movimento = page.getByRole('form', { name: 'Sangria ou suprimento' });
    await movimento.getByLabel('Suprimento').check();
    await movimento.getByLabel('Valor (R$)').fill('20,00');
    await movimento.getByLabel('Motivo').fill('Troco');
    await movimento.getByRole('button', { name: 'Registrar suprimento' }).click();
    await expect(fechar).toContainText('Há 1 venda a sincronizar neste aparelho.');
    await expect(botao).toBeDisabled();
    await context.setOffline(false);
    await expect(fechar).not.toContainText('a sincronizar neste aparelho', { timeout: 15_000 });

    // Registrado: 0,00 inicial + 20,00 de suprimento. Conferido 19,00: falta 1,00.
    await expect(fechar).toContainText('Registrado: R$ 20,00');
    await fechar.getByLabel('Dinheiro na gaveta (R$)').fill('19,00');
    await expect(fechar).toContainText('Falta R$ 1,00');
    // H111 CA2: falta em vermelho; a justificativa só aparece com diferença.
    await expect(fechar.getByText('Falta R$ 1,00')).toHaveClass(/text-ketchup/);
    await fechar.getByLabel('Comprovantes de cartão (R$)').fill('0');
    await expect(fechar).toContainText('Sem diferença');
    await fechar.getByLabel('Dinheiro na gaveta (R$)').fill('20,00');
    await expect(fechar.getByLabel('Justificativa da diferença')).toHaveCount(0);
    await fechar.getByLabel('Dinheiro na gaveta (R$)').fill('21,00');
    await expect(fechar.getByText('Sobra R$ 1,00')).toHaveClass(/text-mostarda-escura/);
    await fechar.getByLabel('Dinheiro na gaveta (R$)').fill('19,00');
    await fechar.getByLabel('Justificativa da diferença').fill('Moeda perdida');

    // H111 CA1: fechar pede confirmação com o resumo; voltar não fecha.
    await botao.click();
    const confirmacao = page.getByRole('alertdialog', { name: 'Fechar o caixa?' });
    await expect(confirmacao.getByRole('definition').first()).toHaveText('R$ 19,00 de R$ 20,00 · Falta R$ 1,00');
    await confirmacao.getByRole('button', { name: 'Voltar e conferir' }).click();
    await expect(confirmacao).toHaveCount(0);
    await expect(fechar).toBeVisible();
    await botao.click();
    await confirmacao.getByRole('button', { name: 'Fechar o caixa' }).click();
    await expect(page.getByRole('region', { name: /^Avisos/ })).toContainText('Caixa fechado. Faltaram R$ 1,00.');
    await expect(page.getByRole('button', { name: 'Abrir caixa' })).toBeVisible();
});

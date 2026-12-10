// H52: insumos e ficha técnica (RF-13, RF-12). Loja própria (C-011).

import { expect, test } from './base';

import { abrirCaixa, lojaPropria, receberEmDinheiro } from './ajuda';

// Cada teste tem a própria loja (e o próprio servidor, quando desliga): rodam em paralelo.
test.describe.configure({ mode: 'parallel' });

test('H52: a dona cadastra insumos e monta a ficha técnica do produto', async ({ page }) => {
    await lojaPropria(page, { nome: 'X-Burger', preco: '25,00' });
    await page.goto('/insumos');
    await expect(page.getByText('Nenhum insumo ainda.')).toBeVisible();
    const novo = page.getByRole('region', { name: 'Novo insumo' });
    await novo.getByLabel('Nome').fill('Pão');
    await novo.getByLabel('Unidade').selectOption('un');
    await novo.getByLabel('Estoque mínimo').fill('20');
    await novo.getByRole('button', { name: 'Cadastrar insumo' }).click();
    await expect(page.getByText('Insumo cadastrado.', { exact: true })).toBeVisible();
    await novo.getByLabel('Nome').fill('Carne');
    await novo.getByLabel('Unidade').selectOption('kg');
    await novo.getByLabel('Estoque mínimo').fill('2,5');
    await novo.getByRole('button', { name: 'Cadastrar insumo' }).click();
    const lista = page.getByRole('region', { name: 'Insumos da loja' }).getByRole('listitem');
    await expect(lista).toHaveCount(2);
    await expect(lista.filter({ hasText: 'Carne' })).toContainText('Mínimo2,5 kg');
    await expect(lista.filter({ hasText: 'Carne' })).toContainText('Saldo0 kg');

    await page.goto('/produtos');
    await page
        .getByRole('link', { name: /^X-Burger/ })
        .first()
        .click();
    const ficha = page.getByRole('form', { name: 'Ficha técnica de X-Burger' });
    await expect(ficha.getByText('Nenhum insumo na ficha.')).toBeVisible();
    await ficha.getByRole('button', { name: 'Adicionar insumo' }).click();
    await ficha.getByLabel('Insumo 1', { exact: true }).selectOption({ label: 'Pão' });
    await ficha.getByLabel('Quantidade do insumo 1 (un)').fill('1');
    await ficha.getByRole('button', { name: 'Adicionar insumo' }).click();
    await ficha.getByLabel('Insumo 2', { exact: true }).selectOption({ label: 'Carne' });
    await ficha.getByLabel('Quantidade do insumo 2 (kg)').fill('0,150');
    await ficha.getByRole('button', { name: 'Salvar ficha' }).click();
    await expect(page.getByText('Ficha técnica salva.', { exact: true })).toBeVisible();

    await page.reload();
    await expect(ficha.getByLabel('Quantidade do insumo 2 (kg)')).toHaveValue('0,15');
    await ficha.getByLabel('Quantidade do insumo 1 (un)').fill('0');
    await ficha.getByRole('button', { name: 'Salvar ficha' }).click();
    await expect(ficha.getByText('A quantidade de cada insumo precisa ser maior que zero.')).toBeVisible();
});

test('H53: a dona cadastra e corrige um fornecedor', async ({ page }) => {
    await lojaPropria(page, { nome: 'X-Burger', preco: '25,00' });
    await page.goto('/fornecedores');
    await expect(page.getByText('Nenhum fornecedor ainda.')).toBeVisible();
    const novo = page.getByRole('region', { name: 'Novo fornecedor' });
    await novo.getByLabel('Nome').fill('Padaria Central');
    await novo.getByLabel('CPF ou CNPJ').fill('11.222.333/0001-81');
    await novo.getByLabel('Contato').fill('(11) 3333-4444');
    await novo.getByRole('button', { name: 'Cadastrar fornecedor' }).click();
    await expect(page.getByText('Fornecedor cadastrado.', { exact: true })).toBeVisible();

    await novo.getByLabel('Nome').fill('Açougue');
    await novo.getByLabel('CPF ou CNPJ').fill('123');
    await novo.getByLabel('Contato').fill('Seu Antônio');
    await novo.getByRole('button', { name: 'Cadastrar fornecedor' }).click();
    await expect(novo.getByText('CPF ou CNPJ inválido: confira os números.')).toBeVisible();
    await novo.getByLabel('CPF ou CNPJ').fill('');
    await novo.getByRole('button', { name: 'Cadastrar fornecedor' }).click();

    const lista = page.getByRole('region', { name: 'Fornecedores da loja' }).getByRole('listitem');
    await expect(lista).toHaveCount(2);
    const padaria = lista.filter({ hasText: 'Padaria Central' });
    await expect(padaria).toContainText('11.222.333/0001-81');
    await padaria.getByText('Editar Padaria Central').click();
    await padaria.getByLabel('Contato').fill('pedidos@padaria.test');
    await padaria.getByRole('button', { name: 'Salvar fornecedor' }).click();
    await expect(page.getByText('Fornecedor salvo.', { exact: true })).toBeVisible();
    await expect(padaria).toContainText('pedidos@padaria.test');
});

test('H54: a dona confirma a entrada de uma compra e o custo médio muda', async ({ page }) => {
    await lojaPropria(page, { nome: 'X-Burger', preco: '25,00' });
    await page.goto('/compras');
    await expect(page.getByText('Cadastre um fornecedor.')).toBeVisible();

    await page.goto('/fornecedores');
    await expect(page.getByText('Nenhum fornecedor ainda.')).toBeVisible();
    const fornecedor = page.getByRole('region', { name: 'Novo fornecedor' });
    await fornecedor.getByLabel('Nome').fill('Açougue do Bairro');
    await fornecedor.getByLabel('Contato').fill('Seu Antônio');
    await fornecedor.getByRole('button', { name: 'Cadastrar fornecedor' }).click();
    await expect(page.getByText('Fornecedor cadastrado.', { exact: true })).toBeVisible();
    await page.goto('/insumos');
    const insumo = page.getByRole('region', { name: 'Novo insumo' });
    await insumo.getByLabel('Nome').fill('Carne');
    await insumo.getByLabel('Unidade').selectOption('kg');
    await insumo.getByRole('button', { name: 'Cadastrar insumo' }).click();
    await expect(page.getByText('Insumo cadastrado.', { exact: true })).toBeVisible();

    await page.goto('/compras');
    const nova = page.getByRole('form', { name: 'Nova compra' });
    await nova.getByLabel('Quantidade do item 1 (kg)').fill('0');
    await nova.getByLabel('Custo por kg do item 1 (R$)').fill('20,00');
    await nova.getByRole('button', { name: 'Confirmar entrada' }).click();
    await expect(nova.getByText('A quantidade de cada item precisa ser maior que zero.')).toBeVisible();

    await nova.getByLabel('Quantidade do item 1 (kg)').fill('10');
    await expect(nova.getByText('Total R$ 200,00')).toBeVisible();
    await nova.getByRole('button', { name: 'Confirmar entrada' }).click();
    await expect(page.getByText('Entrada confirmada: saldo e custo médio atualizados.', { exact: true })).toBeVisible();
    await nova.getByLabel('Quantidade do item 1 (kg)').fill('5');
    await nova.getByLabel('Custo por kg do item 1 (R$)').fill('26,00');
    await nova.getByRole('button', { name: 'Confirmar entrada' }).click();

    const compras = page.getByRole('region', { name: 'Compras recebidas' }).getByRole('listitem').filter({
        hasText: 'Açougue do Bairro',
    });
    await expect(compras).toHaveCount(2);
    await expect(compras.first()).toContainText('R$ 130,00');
    await expect(compras.first()).toContainText('5 kg a R$ 26,00/kg');

    await page.goto('/insumos');
    const carne = page.getByRole('region', { name: 'Insumos da loja' }).getByRole('listitem');
    await expect(carne).toContainText('Saldo15 kg');
    await expect(carne).toContainText('Custo médioR$ 22,00/kg');
});

test('H55: a venda baixa a ficha técnica, avisa o estoque insuficiente e a devolução repõe', async ({ page }) => {
    await lojaPropria(page);
    await page.goto('/insumos');
    const insumo = page.getByRole('region', { name: 'Novo insumo' });
    await insumo.getByLabel('Nome').fill('Lata');
    await insumo.getByLabel('Unidade').selectOption('un');
    await insumo.getByRole('button', { name: 'Cadastrar insumo' }).click();
    await expect(page.getByText('Insumo cadastrado.', { exact: true })).toBeVisible();
    await page.goto('/produtos');
    await page
        .getByRole('link', { name: /^Refrigerante lata/ })
        .first()
        .click();
    const ficha = page.getByRole('form', { name: 'Ficha técnica de Refrigerante lata' });
    await ficha.getByRole('button', { name: 'Adicionar insumo' }).click();
    await ficha.getByLabel('Quantidade do insumo 1 (un)').fill('1');
    await ficha.getByRole('button', { name: 'Salvar ficha' }).click();
    await expect(page.getByText('Ficha técnica salva.', { exact: true })).toBeVisible();

    await abrirCaixa(page);
    await page.goto('/pdv');
    const produtos = page.getByRole('list', { name: 'Produtos' });
    await produtos.getByRole('button', { name: /^Refrigerante lata/ }).click();
    await produtos.getByRole('button', { name: /^Refrigerante lata/ }).click();
    await receberEmDinheiro(page, 'R$ 14,00');
    await expect(page.getByRole('banner', { name: 'Trilho' })).toContainText('0 vendas a sincronizar');

    await page.goto('/insumos');
    await expect(page.getByRole('status').filter({ hasText: 'Estoque insuficiente' })).toContainText('Lata (-2 un)');
    await expect(page.getByRole('region', { name: 'Insumos da loja' })).toContainText('Saldo-2 un');

    await page.goto('/vendas');
    await page.getByRole('region', { name: 'Últimas vendas' }).getByRole('link').first().click();
    const venda = page.getByRole('region', { name: /^Venda / });
    await venda.getByRole('button', { name: 'Devolver itens' }).click();
    const devolucao = page.getByRole('region', { name: 'Devolver itens' });
    await devolucao.getByLabel('Quantidade devolvida de Refrigerante lata').fill('1');
    await devolucao.getByLabel('Motivo').fill('Lata fechada');
    await devolucao.getByRole('button', { name: 'Registrar devolução de R$ 7,00' }).click();
    await expect(
        page.getByText('Devolução registrada. A saída do caixa e a auditoria ficaram registradas.', { exact: true }),
    ).toBeVisible();

    await page.goto('/insumos');
    await expect(page.getByRole('region', { name: 'Insumos da loja' })).toContainText('Saldo-1 un');
});

test('H56 e H144: a dona registra uma perda e ajusta o saldo, com o motivo no histórico; o consumo diz quanto o saldo dura', async ({
    page,
}) => {
    await lojaPropria(page);
    await page.goto('/insumos');
    const novo = page.getByRole('region', { name: 'Novo insumo' });
    await novo.getByLabel('Nome').fill('Queijo');
    await novo.getByLabel('Unidade').selectOption('kg');
    await novo.getByRole('button', { name: 'Cadastrar insumo' }).click();
    await page.getByRole('region', { name: 'Insumos da loja' }).getByRole('link', { name: 'Queijo' }).click();
    await expect(page.getByRole('heading', { level: 1, name: 'Queijo' })).toBeVisible();
    await expect(page.getByText('Nenhum movimento ainda.')).toBeVisible();

    const ajuste = page.getByRole('region', { name: 'Ajustar saldo' });
    await ajuste.getByLabel('Saldo novo (kg)').fill('3');
    await ajuste.getByLabel('Motivo').fill('Contagem da manhã');
    await ajuste.getByRole('button', { name: 'Ajustar saldo' }).click();
    await expect(page.getByText('Saldo ajustado.', { exact: true })).toBeVisible();

    const perda = page.getByRole('region', { name: 'Registrar perda' });
    await perda.getByLabel('Quantidade perdida (kg)').fill('5');
    await perda.getByLabel('Motivo').fill('Mofou');
    await perda.getByRole('button', { name: 'Registrar perda' }).click();
    await expect(perda.getByText('A perda passa do saldo de 3 kg. Ajuste o saldo antes.')).toBeVisible();
    await perda.getByLabel('Quantidade perdida (kg)').fill('0,5');
    await perda.getByRole('button', { name: 'Registrar perda' }).click();
    await expect(page.getByText('Perda registrada.', { exact: true })).toBeVisible();

    const movimentos = page.getByRole('region', { name: 'Movimentos' }).getByRole('listitem');
    await expect(movimentos).toHaveCount(2);
    await expect(movimentos.first()).toContainText('Perda');
    await expect(movimentos.first()).toContainText('Mofou');
    await expect(movimentos.first()).toContainText('Saldo de 3 kg para 2,5 kg');
    await expect(movimentos.last()).toContainText('Ajuste');
    await expect(movimentos.last()).toContainText('Contagem da manhã');
    await expect(movimentos.last()).toContainText('Saldo de 0 kg para 3 kg');
    await expect(page.getByText('Saldo 2,5 kg.')).toBeVisible();

    // H144: a perda conta como consumo; 0,5 kg em 14 dias faz 2,5 kg durarem 69 dias.
    await page.goto('/insumos');
    const queijo = page
        .getByRole('region', { name: 'Insumos da loja' })
        .getByRole('listitem')
        .filter({ hasText: 'Queijo' });
    await expect(queijo).toContainText('dura 69 dias');
    await expect(page.getByText('Acaba em até 3 dias:')).toHaveCount(0);

    // Mais 2 kg perdidos: 0,5 kg duram 2 dias, e a compra sugere o bastante para 7.
    await queijo.getByRole('link', { name: 'Queijo' }).click();
    await perda.getByLabel('Quantidade perdida (kg)').fill('2');
    await perda.getByLabel('Motivo').fill('Caiu no chão');
    await perda.getByRole('button', { name: 'Registrar perda' }).click();
    await expect(page.getByText('Perda registrada.', { exact: true })).toBeVisible();
    await page.goto('/fornecedores');
    const fornecedor = page.getByRole('region', { name: 'Novo fornecedor' });
    await fornecedor.getByLabel('Nome').fill('Laticínios Serra');
    await fornecedor.getByLabel('Contato').fill('(51) 3333-5555');
    await fornecedor.getByRole('button', { name: 'Cadastrar fornecedor' }).click();
    await expect(page.getByText('Fornecedor cadastrado.', { exact: true })).toBeVisible();
    await page.goto('/insumos');
    const acabando = page.getByRole('status').filter({ hasText: 'Acaba em até 3 dias:' });
    await expect(acabando).toContainText('Queijo (2 dias)');
    await acabando.getByRole('link', { name: 'Comprar para 7 dias' }).click();
    const compra = page.getByRole('form', { name: 'Nova compra' });
    await expect(compra.getByLabel('Insumo 1').locator('option:checked')).toHaveText('Queijo');
    await expect(compra.getByLabel('Quantidade do item 1 (kg)')).toHaveValue('0,75');
});

test('H57: a dona conta o estoque, vê a diferença e conclui o inventário', async ({ page }) => {
    await lojaPropria(page);
    await page.goto('/insumos');
    const novo = page.getByRole('region', { name: 'Novo insumo' });
    for (const nome of ['Pão', 'Queijo']) {
        await novo.getByLabel('Nome').fill(nome);
        await novo.getByLabel('Unidade').selectOption(nome === 'Pão' ? 'un' : 'kg');
        await novo.getByRole('button', { name: 'Cadastrar insumo' }).click();
        await expect(page.getByRole('region', { name: 'Insumos da loja' })).toContainText(nome);
    }

    await page.goto('/inventarios');
    await expect(page.getByText('Nenhum inventário ainda.')).toBeVisible();
    await page.getByRole('button', { name: 'Começar inventário' }).click();
    await expect(
        page.getByText('Inventário aberto. Conte cada insumo e conclua no fim.', { exact: true }),
    ).toBeVisible();
    const contagem = page.getByRole('form', { name: 'Contagem' });
    await contagem.getByLabel('Contado de Pão (un)').fill('12');
    await expect(contagem.getByText('No sistema: 0 un. Diferença: +12 un')).toBeVisible();
    await expect(contagem.getByRole('button', { name: 'Concluir inventário' })).toBeDisabled();
    await contagem.getByRole('button', { name: 'Salvar contagem' }).click();
    await expect(page.getByText('Contagem salva.', { exact: true })).toBeVisible();

    await contagem.getByRole('button', { name: 'Concluir inventário' }).click();
    await expect(
        page.getByText('Inventário concluído: saldos ajustados pela contagem.', { exact: true }),
    ).toBeVisible();
    const diferencas = page.getByRole('region', { name: 'Diferenças' }).getByRole('listitem');
    await expect(diferencas.filter({ hasText: 'Pão' })).toContainText('Sistema 0 un, contado 12 un, diferença +12 un');
    await expect(diferencas.filter({ hasText: 'Queijo' })).toContainText('Não contado');

    await page.goto('/insumos');
    const lista = page.getByRole('region', { name: 'Insumos da loja' }).getByRole('listitem');
    await expect(lista.filter({ hasText: 'Pão' })).toContainText('Saldo12 un');
    await expect(lista.filter({ hasText: 'Queijo' })).toContainText('Saldo0 kg');
});

test('H58: mínimo avisa na retaguarda e a loja escolhe bloquear ou avisar a venda sem estoque', async ({
    page,
    context,
}) => {
    await lojaPropria(page);
    await page.goto('/insumos');
    const novo = page.getByRole('region', { name: 'Novo insumo' });
    await novo.getByLabel('Nome').fill('Lata');
    await novo.getByLabel('Unidade').selectOption('un');
    await novo.getByLabel('Estoque mínimo').fill('5');
    await novo.getByRole('button', { name: 'Cadastrar insumo' }).click();
    await expect(page.getByRole('status').filter({ hasText: 'Abaixo do mínimo' })).toContainText('Lata (0 un de 5 un)');
    await page.goto('/');
    await expect(page.getByText('1 insumo abaixo do mínimo.')).toBeVisible();

    await page.goto('/produtos');
    await page
        .getByRole('link', { name: /^Refrigerante lata/ })
        .first()
        .click();
    const ficha = page.getByRole('form', { name: 'Ficha técnica de Refrigerante lata' });
    await ficha.getByRole('button', { name: 'Adicionar insumo' }).click();
    await ficha.getByLabel('Quantidade do insumo 1 (un)').fill('1');
    await ficha.getByRole('button', { name: 'Salvar ficha' }).click();
    await expect(page.getByText('Ficha técnica salva.', { exact: true })).toBeVisible();

    await page.goto('/insumos');
    const regra = page.getByRole('region', { name: 'Venda sem estoque' });
    await regra.getByLabel(/^Bloquear/).check();
    await regra.getByRole('button', { name: 'Salvar regra' }).click();
    await expect(page.getByText('Venda com internet sem estoque agora é bloqueada.', { exact: true })).toBeVisible();

    await abrirCaixa(page);
    await page.goto('/pdv');
    await page
        .getByRole('list', { name: 'Produtos' })
        .getByRole('button', { name: /^Refrigerante lata/ })
        .click();
    await page.getByRole('button', { name: /^F2 Dinheiro/ }).click();
    await expect(page.getByRole('alert').filter({ hasText: 'Estoque insuficiente' })).toContainText(
        'Lata (faltam 1 un). A loja não vende sem estoque',
    );
    await expect(page.getByRole('region', { name: 'Pagamento' })).toHaveCount(0);

    // Com bloquear, a conferência que volta com erro do servidor não deixa vender.
    await page.route('**/estoque/conferencia', (rota) => rota.fulfill({ status: 500, body: '' }));
    await page.getByRole('button', { name: /^F2 Dinheiro/ }).click();
    await expect(page.getByRole('alert').filter({ hasText: 'Não deu para conferir o estoque' })).toBeVisible();
    await expect(page.getByRole('region', { name: 'Pagamento' })).toHaveCount(0);
    await page.unroute('**/estoque/conferencia');

    // Sem internet não há conferência: a venda segue mesmo com bloquear (arquitetura 8.6).
    await context.setOffline(true);
    await receberEmDinheiro(page, 'R$ 7,00');
    await expect(page.getByText(/^Pedido .* recebido\./)).toBeVisible();
    await context.setOffline(false);
    await expect(page.getByRole('banner', { name: 'Trilho' })).toContainText('0 vendas a sincronizar', {
        timeout: 15_000,
    });

    await page.goto('/insumos');
    await regra.getByLabel(/^Avisar/).check();
    await regra.getByRole('button', { name: 'Salvar regra' }).click();
    await expect(page.getByText('Venda sem estoque agora só avisa.', { exact: true })).toBeVisible();
    await page.goto('/pdv');
    await page
        .getByRole('list', { name: 'Produtos' })
        .getByRole('button', { name: /^Refrigerante lata/ })
        .click();
    // Avisar: o PDV diz o que falta e o pagamento abre.
    const receber = page.getByRole('button', { name: 'F9 Receber R$ 7,00' });
    await receber.click();
    await expect(page.getByRole('region', { name: 'Pagamento' })).toBeVisible();
    await expect(page.getByRole('status').filter({ hasText: 'Estoque insuficiente' })).toContainText(
        'Lata (faltam 2 un). A venda segue e o saldo fica negativo.',
    );
    await receber.click();
    await expect(page.getByText(/^Pedido .* recebido\./)).toBeVisible();
    await expect(page.getByRole('banner', { name: 'Trilho' })).toContainText('0 vendas a sincronizar');
    await page.goto('/insumos');
    await expect(page.getByRole('region', { name: 'Insumos da loja' })).toContainText('Saldo-2 un');
});

test('H114 e H117: o aviso de estoque baixo leva à compra com o que falta já na lista; a prazo vira conta a pagar; o fornecedor mostra a compra (H118)', async ({
    page,
}) => {
    await lojaPropria(page);
    await page.goto('/fornecedores');
    await expect(page.getByText('Nenhum fornecedor ainda.')).toBeVisible();
    const fornecedor = page.getByRole('region', { name: 'Novo fornecedor' });
    await fornecedor.getByLabel('Nome').fill('Distribuidora Sul');
    await fornecedor.getByLabel('Contato').fill('(51) 3333-4444');
    await fornecedor.getByRole('button', { name: 'Cadastrar fornecedor' }).click();
    await expect(page.getByText('Fornecedor cadastrado.', { exact: true })).toBeVisible();
    await page.goto('/insumos');
    const novo = page.getByRole('region', { name: 'Novo insumo' });
    await novo.getByLabel('Nome').fill('Lata');
    await novo.getByLabel('Unidade').selectOption('un');
    await novo.getByLabel('Estoque mínimo').fill('5');
    await novo.getByRole('button', { name: 'Cadastrar insumo' }).click();
    await expect(
        page
            .getByRole('status')
            .filter({ hasText: 'Abaixo do mínimo' })
            .getByRole('link', { name: 'Comprar o que falta' }),
    ).toHaveAttribute('href', '/compras?repor=1');

    // CA1: do Painel para a compra, com o insumo abaixo do mínimo na lista.
    await page.goto('/');
    await page.getByRole('link', { name: 'Comprar o que falta' }).click();
    await expect(page).toHaveURL(/\/compras\?repor=1$/);
    const compra = page.getByRole('form', { name: 'Nova compra' });
    await expect(compra.getByLabel('Insumo 1').locator('option:checked')).toHaveText('Lata');
    // CA2: sugere o que falta para o mínimo; o usuário muda antes de salvar.
    await expect(compra.getByLabel('Quantidade do item 1 (un)')).toHaveValue('5');
    await compra.getByLabel('Quantidade do item 1 (un)').fill('6');
    await compra.getByLabel('Custo por un do item 1 (R$)').fill('3,00');
    // H117: a prazo vira conta a pagar, e uma leva à outra.
    await compra.getByLabel('A prazo').check();
    await compra.getByLabel('Vencimento').fill('2027-01-10');
    await compra.getByRole('button', { name: 'Confirmar entrada' }).click();
    await expect(page.getByText('Entrada confirmada e conta a pagar lançada.', { exact: true })).toBeVisible();
    const recebida = page.getByRole('region', { name: 'Compras recebidas' }).getByRole('listitem').first();
    await expect(recebida).toContainText('A prazo, vence 10/01/2027.');
    await recebida.getByRole('link', { name: 'Ver a conta a pagar' }).click();
    await expect(page).toHaveURL(/\/contas#conta-\d+$/);
    const conta = page.getByRole('list', { name: 'Contas por vencimento' }).getByRole('listitem').first();
    await expect(conta).toContainText('R$ 18,00');
    await conta.getByRole('link', { name: 'Compra de Distribuidora Sul' }).click();
    await expect(page).toHaveURL(/\/compras#compra-\d+$/);

    // H118: a página do fornecedor mostra a compra e o custo de cada insumo.
    await page.goto('/fornecedores');
    await page.getByRole('link', { name: 'Distribuidora Sul' }).click();
    await expect(page.getByRole('heading', { level: 1, name: 'Distribuidora Sul' })).toBeVisible();
    await expect(page.getByRole('region', { name: 'Compras' })).toContainText('A prazo, vence 10/01/2027.');
    await expect(
        page.getByRole('region', { name: 'Custo por insumo' }).getByRole('row', { name: /^Lata/ }),
    ).toContainText(/R\$ 3,00\/un.*Primeira compra/);
    // H148: e o que a loja deve a ele.
    await expect(page.getByRole('region', { name: 'Contas em aberto' })).toContainText('Total devido: R$ 18,00');

    // H148: conta lançada à mão pode escolher o fornecedor; sem texto, leva o nome dele.
    await page.goto('/contas');
    await page.getByLabel('Fornecedor').selectOption({ label: 'Distribuidora Sul' });
    await page.getByLabel('Valor total (R$)').fill('5,00');
    await page.getByLabel('Vencimento', { exact: true }).fill('2027-02-01');
    await page.getByRole('button', { name: 'Lançar conta' }).click();
    await expect(
        page.getByRole('list', { name: 'Contas por vencimento' }).getByRole('link', { name: 'Distribuidora Sul' }),
    ).toBeVisible();

    await page.goto('/insumos');
    await expect(page.getByRole('status').filter({ hasText: 'Abaixo do mínimo' })).toHaveCount(0);
    await expect(page.getByRole('region', { name: 'Insumos da loja' })).toContainText('Saldo6 un');
});

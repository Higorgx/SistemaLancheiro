// H51: cancelar, estornar, devolver e reabrir venda (RF-24). Loja própria (C-011).

import { expect, test } from './base';

import { abrirCaixa, lojaPropria, receberEmDinheiro } from './ajuda';

test('H51: a dona devolve um item e estorna o resto pelo painel ao lado da venda; sem internet não corrige', async ({
    page,
    context,
}) => {
    await lojaPropria(page);
    await abrirCaixa(page);
    await page.goto('/pdv');
    const produtos = page.getByRole('list', { name: 'Produtos' });
    await produtos.getByRole('button', { name: /^Refrigerante lata/ }).click();
    await produtos.getByRole('button', { name: /^Refrigerante lata/ }).click();
    await receberEmDinheiro(page, 'R$ 14,00');
    await expect(page.getByText(/^Pedido .* recebido\./)).toBeVisible();
    await expect(page.getByRole('banner', { name: 'Trilho' })).toContainText('0 vendas a sincronizar');

    await page.goto('/vendas');
    await expect(page.getByRole('heading', { level: 1, name: 'Vendas' })).toBeVisible();
    await page.getByRole('region', { name: 'Últimas vendas' }).getByRole('link').first().click();
    const venda = page.getByRole('region', { name: /^Venda / });
    await expect(venda).toContainText('Paga');

    await venda.getByRole('button', { name: 'Devolver itens' }).click();
    const devolucao = page.getByRole('region', { name: 'Devolver itens' });
    await expect(devolucao.getByLabel('E-mail de quem autoriza')).toHaveCount(0);
    await devolucao.getByLabel('Quantidade devolvida de Refrigerante lata').fill('1');
    await devolucao.getByLabel('Motivo').fill('Lata amassada');
    await devolucao.getByRole('button', { name: 'Registrar devolução de R$ 7,00' }).click();
    await expect(
        page.getByText('Devolução registrada. A saída do caixa e a auditoria ficaram registradas.', { exact: true }),
    ).toBeVisible();
    await expect(venda.getByRole('list', { name: 'Itens' })).toContainText('1 devolvido');
    await expect(venda.getByRole('list', { name: 'Saídas do caixa' })).toContainText('R$ 7,00');
    await expect(venda.getByRole('button', { name: 'Reabrir' })).toHaveCount(0);

    await venda.getByRole('button', { name: 'Estornar' }).click();
    const estorno = page.getByRole('region', { name: 'Estornar a venda' });
    await context.setOffline(true);
    await expect(estorno.getByText('Sem internet: a correção só vale com conexão.')).toBeVisible();
    await expect(estorno.getByRole('button', { name: 'Estornar venda' })).toBeDisabled();
    await context.setOffline(false);
    await estorno.getByLabel('Motivo').fill('Cliente desistiu');
    await estorno.getByRole('button', { name: 'Estornar venda' }).click();
    await expect(
        page.getByText('Venda estornada. A saída do caixa e a auditoria ficaram registradas.', { exact: true }),
    ).toBeVisible();
    await expect(venda).toContainText('Estornada');
    await expect(venda.getByRole('list', { name: 'Saídas do caixa' }).getByRole('listitem')).toHaveCount(2);
    await expect(venda).toContainText('Venda revertida: não há mais correção.');
});

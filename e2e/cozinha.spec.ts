// C-012 (D-58): venda desfeita depois de chegar à cozinha fica na fila, riscada, até a cozinha tirar.
// Loja própria (C-011).

import { expect, test } from './base';

import { abrirCaixa, lojaPropria, receberEmDinheiro } from './ajuda';

test('C-012: venda estornada fica na fila da cozinha como "não preparar" até sair pelo "Tirar da fila"', async ({
    page,
}) => {
    await lojaPropria(page);
    await abrirCaixa(page);
    await page.goto('/pdv');
    await page
        .getByRole('list', { name: 'Produtos' })
        .getByRole('button', { name: /^Refrigerante lata/ })
        .click();
    await receberEmDinheiro(page, 'R$ 7,00');
    await expect(page.getByText(/^Pedido .* recebido\./)).toBeVisible();
    await expect(
        page.getByRole('banner', { name: 'Trilho' }).getByText('0 vendas a sincronizar', { exact: true }),
    ).toBeVisible({ timeout: 30_000 });

    await page.goto('/cozinha');
    const fila = page.getByRole('list', { name: 'Fila da cozinha' });
    await expect(fila.getByRole('region', { name: /^Pedido / })).toHaveCount(1);
    await expect(fila).toContainText('Refrigerante lata');
    await expect(fila).not.toContainText('não preparar');

    await page.goto('/vendas');
    await page.getByRole('region', { name: 'Últimas vendas' }).getByRole('link').first().click();
    const venda = page.getByRole('region', { name: /^Venda / });
    await venda.getByRole('button', { name: 'Estornar', exact: true }).click();
    const estorno = page.getByRole('region', { name: 'Estornar a venda' });
    await estorno.getByLabel('Motivo').fill('Cliente desistiu');
    await estorno.getByRole('button', { name: 'Estornar venda' }).click();
    await expect(venda).toContainText('Estornada');

    await page.goto('/cozinha');
    await expect(fila.getByText('Estornada: não preparar', { exact: true })).toBeVisible();
    await fila.getByRole('button', { name: 'Tirar da fila' }).click();
    await expect(page.getByText('Nenhum pedido na fila.')).toBeVisible();
});

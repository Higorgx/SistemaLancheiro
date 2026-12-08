// Fase 5: caixa (H36 em diante).

import { expect, test } from '@playwright/test';

import { entrar, USUARIOS } from './ajuda';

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

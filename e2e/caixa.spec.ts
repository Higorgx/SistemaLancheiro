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

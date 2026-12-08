import { expect, test } from '@playwright/test';

test('o proprietário cria a loja pelo cadastro e cai no painel dela', async ({ page }) => {
    const email = `dono-${Date.now()}@lojanova.test`;
    await page.goto('/login');
    await page.getByRole('link', { name: 'Criar minha loja' }).click();
    await expect(page.getByRole('heading', { name: 'Criar minha loja' })).toBeVisible();

    await page.getByLabel('Seu nome').fill('Paula Ribeiro');
    await page.getByLabel('E-mail').fill(email);
    await page.getByLabel('Senha').fill('senha-da-loja');
    await page.getByLabel('Nome da loja').fill('Lanches da Paula');
    await page.getByRole('radio', { name: /Só delivery/ }).check();
    await page.getByRole('button', { name: 'Criar loja' }).click();

    await expect(page).toHaveURL(/\/$/);
    await expect(page.getByRole('heading', { name: 'Painel' })).toBeVisible();
    await expect(page.getByRole('banner')).toContainText('Lanches da Paula');
    await expect(page.getByRole('button', { name: /Paula Ribeiro/ })).toBeVisible();

    // O mesmo e-mail não cria outra loja: o erro aparece no campo.
    await page.context().clearCookies();
    await page.goto('/cadastro');
    await page.getByLabel('Seu nome').fill('Paula Ribeiro');
    await page.getByLabel('E-mail').fill(email);
    await page.getByLabel('Senha').fill('senha-da-loja');
    await page.getByLabel('Nome da loja').fill('Outra loja');
    await page.getByRole('button', { name: 'Criar loja' }).click();
    await expect(page.getByText('Este e-mail já tem conta.')).toBeVisible();
    // O foco vai para o campo que errou (docs/design.md, 14).
    await expect(page.getByLabel('E-mail')).toBeFocused();
    await expect(page).toHaveURL(/\/cadastro$/);
});

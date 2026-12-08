import { expect, test } from '@playwright/test';

import { entrar, SENHA, USUARIOS } from './ajuda';

test('senha errada mostra o erro no campo e não entra', async ({ page }) => {
    await page.goto('/login');
    await page.getByLabel('E-mail').fill(USUARIOS.vendedorZe);
    await page.getByLabel('Senha').fill('senha-errada');
    await page.getByRole('button', { name: 'Entrar' }).click();

    await expect(page.getByText('E-mail ou senha incorretos.')).toBeVisible();
    await expect(page.getByLabel('E-mail')).toHaveAttribute('aria-invalid', 'true');
    await expect(page).toHaveURL(/\/login$/);
});

test('o contador entra, escolhe a loja, troca de loja e sai', async ({ page }) => {
    await entrar(page, USUARIOS.contador, SENHA);

    await expect(page).toHaveURL(/\/lojas$/);
    await expect(page.getByRole('heading', { name: 'Em qual loja você vai trabalhar?' })).toBeVisible();
    await page.getByRole('button', { name: 'Lancheria do Zé' }).click();

    await expect(page).toHaveURL(/\/$/);
    await expect(page.getByText('Seu perfil nesta loja: Contador.')).toBeVisible();
    await expect(page.getByRole('banner').getByText('Lancheria do Zé')).toBeVisible();

    await page.getByRole('link', { name: 'Trocar loja' }).click();
    await page.getByRole('button', { name: 'Hamburgueria Centro' }).click();
    await expect(page.getByRole('banner').getByText('Hamburgueria Centro')).toBeVisible();

    await page.getByRole('button', { name: 'Sair' }).click();
    await expect(page).toHaveURL(/\/login$/);
    await page.goto('/pdv');
    await expect(page).toHaveURL(/\/login$/);
});

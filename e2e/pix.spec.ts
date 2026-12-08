// H100: o Proprietário cadastra a chave Pix da loja com a senha de novo (RF-10 CA5, RN-16).

import { expect, test } from '@playwright/test';

test('o proprietário cadastra a chave Pix com a senha de novo', async ({ page }) => {
    // Loja própria do teste, para não mexer no Pix das lojas de demonstração.
    await page.goto('/cadastro');
    await page.getByLabel('Seu nome').fill('Paula Ribeiro');
    await page.getByLabel('E-mail').fill(`dona-${Date.now()}@pix.test`);
    await page.getByLabel('Senha').fill('senha-da-loja');
    await page.getByLabel('Nome da loja').fill('Lanches da Paula');
    await page.getByRole('radio', { name: /Balcão \+ mesas/ }).check();
    await page.getByRole('button', { name: 'Criar loja' }).click();
    await expect(page).toHaveURL(/\/$/);

    await page.getByRole('navigation', { name: 'Menu principal' }).getByRole('link', { name: 'Pix' }).click();
    await expect(page.getByRole('heading', { level: 1, name: 'Pix da loja' })).toBeVisible();
    await expect(page.getByRole('radio', { name: /Pix pela chave/ })).toBeChecked();

    await page.getByLabel('Tipo da chave').selectOption('cpf');
    await page.getByLabel('Chave Pix').fill('529.982.247-24');
    await page.getByLabel('Nome do recebedor').fill('Paula Ribeiro');
    await page.getByLabel('Cidade').fill('Porto Alegre');
    await page.getByLabel('Sua senha').fill('senha-da-loja');
    await page.getByRole('button', { name: 'Salvar Pix' }).click();
    await expect(page.getByText('CPF inválido: confira os 11 números.')).toBeVisible();
    await expect(page.getByLabel('Chave Pix')).toBeFocused();

    await page.getByLabel('Chave Pix').fill('529.982.247-25');
    await page.getByLabel('Sua senha').fill('senha-errada');
    await page.getByRole('button', { name: 'Salvar Pix' }).click();
    await expect(page.getByText('Senha não confere.')).toBeVisible();

    await page.getByLabel('Sua senha').fill('senha-da-loja');
    await page.getByRole('button', { name: 'Salvar Pix' }).click();
    await expect(page.getByText('Pix da loja salvo.', { exact: true })).toBeVisible();
    await page.reload();
    await expect(page.getByLabel('Chave Pix')).toHaveValue('52998224725');
    await expect(page.getByLabel('Sua senha')).toHaveValue('');
});

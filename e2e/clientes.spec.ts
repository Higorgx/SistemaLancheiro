// H47: cadastro de cliente com telefone e CPF/CNPJ validados (RF-25 CA1, CA2). Loja própria (C-011).

import { expect, test } from '@playwright/test';

import { lojaPropria } from './ajuda';

test('H47: cadastra cliente com máscara e mostra o erro no campo inválido', async ({ page }) => {
    await lojaPropria(page);
    await page.goto('/clientes');
    await expect(page.getByText('Nenhum cliente ainda.')).toBeVisible();

    const novo = page.getByRole('region', { name: 'Novo cliente' });
    await novo.getByLabel('Nome').fill('Ana Paula');
    await novo.getByLabel('Telefone').fill('11 8765-432');
    await novo.getByLabel('CPF ou CNPJ').fill('529.982.247-24');
    await novo.getByRole('button', { name: 'Cadastrar cliente' }).click();
    await expect(novo.getByText('Telefone inválido: use o DDD e o número, como (11) 98765-4321.')).toBeVisible();
    await expect(novo.getByLabel('Telefone')).toBeFocused();
    await expect(novo.getByLabel('Telefone')).toHaveAttribute('aria-invalid', 'true');

    await novo.getByLabel('Telefone').fill('(11) 98765-4321');
    await novo.getByRole('button', { name: 'Cadastrar cliente' }).click();
    await expect(novo.getByText('CPF ou CNPJ inválido: confira os números.')).toBeVisible();
    await expect(novo.getByLabel('CPF ou CNPJ')).toBeFocused();

    await novo.getByLabel('CPF ou CNPJ').fill('529.982.247-25');
    await novo.getByRole('button', { name: 'Cadastrar cliente' }).click();
    const lista = page.getByRole('region', { name: 'Clientes da loja' });
    const linha = lista.getByRole('listitem').filter({ hasText: 'Ana Paula' });
    await expect(linha).toContainText('(11) 98765-4321');
    await expect(linha).toContainText('CPF 529.982.247-25');
    await expect(novo.getByLabel('Nome')).toHaveValue('');
});

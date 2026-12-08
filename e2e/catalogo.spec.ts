// Fase 3: cadastro do catálogo pela tela (H26, H27).

import { expect, test } from '@playwright/test';

import { entrar, USUARIOS } from './ajuda';

test('H27: o dono cadastra produto com preço em reais e o deixa indisponível', async ({ page }) => {
    const nome = `X-Frango ${Date.now()}`;
    await entrar(page, USUARIOS.proprietarioZe);
    await page.goto('/produtos');
    await expect(page.getByRole('heading', { level: 2, name: 'Lanches' })).toBeVisible();

    const novo = page.getByRole('region', { name: 'Novo produto' });
    await novo.getByLabel('Categoria').selectOption({ label: 'Lanches' });
    await novo.getByLabel('Nome').fill(nome);
    await novo.getByLabel('Preço (R$)').fill('27,50');
    await novo.getByRole('button', { name: 'Criar produto' }).click();

    const lista = page.getByRole('region', { name: 'Produtos por categoria' });
    const linha = lista.getByRole('listitem').filter({ hasText: nome });
    await expect(linha).toContainText('R$ 27,50');
    await expect(novo.getByLabel('Nome')).toHaveValue('');

    await linha.getByText(nome).click();
    await linha.getByLabel('Disponível para venda').uncheck();
    await linha.getByRole('button', { name: 'Salvar produto' }).click();
    await expect(lista.getByRole('listitem').filter({ hasText: nome })).toContainText('Indisponível');

    // Preço que não é número volta com o erro no campo.
    await novo.getByLabel('Nome').fill(`${nome} 2`);
    await novo.getByLabel('Preço (R$)').fill('vinte');
    await novo.getByRole('button', { name: 'Criar produto' }).click();
    await expect(novo.getByText('Informe o preço.')).toBeVisible();
    await expect(novo.getByLabel('Preço (R$)')).toBeFocused();
});

test('H26: o vendedor vê as categorias e os produtos sem formulário de edição', async ({ page }) => {
    await entrar(page, USUARIOS.vendedorZe);
    await page.goto('/categorias');
    await expect(page.getByRole('listitem').filter({ hasText: 'Lanches' })).toBeVisible();
    await expect(page.getByRole('heading', { name: 'Nova categoria' })).toHaveCount(0);
    await page.goto('/produtos');
    await expect(
        page
            .getByRole('region', { name: 'Produtos por categoria' })
            .getByRole('listitem')
            .filter({ hasText: 'X-Burger' }),
    ).toContainText('R$ 25,00');
    await expect(page.getByRole('heading', { name: 'Novo produto' })).toHaveCount(0);
});

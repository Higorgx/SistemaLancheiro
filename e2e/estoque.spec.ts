// H52: insumos e ficha técnica (RF-13, RF-12). Loja própria (C-011).

import { expect, test } from './base';

import { lojaPropria } from './ajuda';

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

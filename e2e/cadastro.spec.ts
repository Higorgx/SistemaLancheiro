import { expect, test } from './base';

import { cadastrarPelaTela, preencherEndereco } from './ajuda';

test('o cadastro pede só a conta; o primeiro acesso obriga os dados da loja e cai no painel', async ({ page }) => {
    const email = `dono-${Date.now()}@lojanova.test`;
    await page.goto('/login');
    await page.getByRole('link', { name: 'Criar minha loja' }).click();
    await expect(page.getByRole('heading', { name: 'Criar minha loja' })).toBeVisible();
    // Só a conta: nome da loja, modelo e endereço vêm depois de entrar.
    await expect(page.getByLabel('Nome da loja')).toHaveCount(0);
    await expect(page.getByLabel('CEP')).toHaveCount(0);

    await page.getByLabel('Seu nome').fill('Paula Ribeiro');
    await page.getByLabel('E-mail').fill(email);
    await page.getByLabel('Senha').fill('senha-da-loja');
    await page.getByRole('button', { name: 'Criar conta' }).click();

    await expect(page).toHaveURL(/\/lojas\/nova$/);
    await expect(page.getByRole('heading', { name: 'Dados da sua loja' })).toBeVisible();
    // Sem os dados da loja, o sistema não abre: qualquer tela volta para eles.
    await page.goto('/pdv');
    await expect(page).toHaveURL(/\/lojas\/nova$/);

    await page.getByLabel('Nome da loja').fill('Lanches da Paula');
    await page.getByRole('radio', { name: /Só delivery/ }).check();
    await preencherEndereco(page);
    await page.getByRole('button', { name: 'Salvar e começar' }).click();

    await expect(page).toHaveURL(/\/$/);
    await expect(page.getByRole('heading', { name: 'Painel' })).toBeVisible();
    await expect(page.getByRole('banner')).toContainText('Lanches da Paula');
    await expect(page.getByRole('button', { name: /Paula Ribeiro/ })).toBeVisible();

    // O mesmo e-mail não cria outra conta: o erro aparece no campo.
    await page.context().clearCookies();
    await page.goto('/cadastro');
    await page.getByLabel('Seu nome').fill('Paula Ribeiro');
    await page.getByLabel('E-mail').fill(email);
    await page.getByLabel('Senha').fill('senha-da-loja');
    await page.getByRole('button', { name: 'Criar conta' }).click();
    await expect(page.getByText('Este e-mail já tem conta.')).toBeVisible();
    // O foco vai para o campo que errou (docs/design.md, 14).
    await expect(page.getByLabel('E-mail')).toBeFocused();
    await expect(page).toHaveURL(/\/cadastro$/);
});

test('quem já tem conta cria outra loja pela escolha de lojas (C-007)', async ({ page }) => {
    await cadastrarPelaTela(page, {
        nome: 'Rui Costa',
        email: `rui-${Date.now()}@lojanova.test`,
        loja: 'Lanches do Rui',
        modelo: /Balcão \+ mesas/,
    });
    await expect(page.getByRole('heading', { name: 'Painel' })).toBeVisible();

    await page.goto('/lojas');
    await page.getByRole('link', { name: 'Criar outra loja' }).click();
    await expect(page.getByRole('heading', { name: 'Criar outra loja' })).toBeVisible();
    await page.getByLabel('Nome da loja').fill('Rui Delivery');
    await preencherEndereco(page);
    await page.getByRole('radio', { name: /Só delivery/ }).check();
    await page.getByRole('button', { name: 'Criar loja' }).click();
    await expect(page.getByRole('heading', { name: 'Painel' })).toBeVisible();
    await expect(page.getByRole('banner')).toContainText('Rui Delivery');

    await page.goto('/lojas');
    await expect(page.getByRole('button', { name: /Lanches do Rui/ })).toBeVisible();
    await expect(page.getByRole('button', { name: /Rui Delivery/ })).toBeVisible();
});

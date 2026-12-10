// H17: o Proprietário altera a configuração da loja e reaplica o modelo (RF-01 CA3).

import { expect, test } from './base';

import { entrar, preencherEndereco, USUARIOS } from './ajuda';

test('o proprietário altera telefone e módulos e reaplica o modelo da loja', async ({ page }) => {
    // Loja própria do teste, para não mexer nas lojas de demonstração que outros testes usam.
    await page.goto('/cadastro');
    await page.getByLabel('Seu nome').fill('Paula Ribeiro');
    await page.getByLabel('E-mail').fill(`dona-${Date.now()}@configura.test`);
    await page.getByLabel('Senha').fill('senha-da-loja');
    await page.getByLabel('Nome da loja').fill('Lanches da Paula');
    await preencherEndereco(page);
    await page.getByRole('radio', { name: /Balcão \+ mesas/ }).check();
    await page.getByRole('button', { name: 'Criar loja' }).click();
    await expect(page).toHaveURL(/\/$/);

    const menu = page.getByRole('navigation', { name: 'Menu principal' });
    await menu.getByRole('button', { name: 'Configurações' }).click();
    await menu.getByRole('link', { name: 'Configurações' }).click();
    await expect(page.getByRole('heading', { level: 1, name: 'Configurações' })).toBeVisible();
    await expect(page.getByRole('checkbox', { name: 'Mesas' })).toBeChecked();

    await page.getByLabel('Nome da loja').fill('Lanches da Paula Grill');
    await page.getByLabel('Telefone').fill('(11) 97777-6666');
    await page.getByRole('checkbox', { name: 'Mesas' }).uncheck();
    await page.getByRole('button', { name: 'Salvar configurações' }).click();
    await expect(page.getByText('Configurações salvas.', { exact: true })).toBeVisible();

    await page.reload();
    await expect(page.getByLabel('Telefone')).toHaveValue('(11) 97777-6666');
    await expect(page.getByRole('checkbox', { name: 'Mesas' })).not.toBeChecked();
    await expect(page.getByRole('banner')).toContainText('Lanches da Paula Grill');

    // Reaplicar o modelo pede confirmação e volta os módulos ao padrão dele.
    await page.getByRole('button', { name: 'Aplicar modelo' }).click();
    const dialogo = page.getByRole('alertdialog', { name: 'Aplicar o modelo Balcão + mesas?' });
    await expect(dialogo.getByRole('button', { name: 'Manter como está' })).toBeFocused();
    await dialogo.getByRole('button', { name: 'Aplicar modelo' }).click();
    await expect(page.getByText('Modelo aplicado. Os módulos voltaram ao padrão dele.', { exact: true })).toBeVisible();
    await expect(page.getByRole('checkbox', { name: 'Mesas' })).toBeChecked();

    // Sair com alteração não salva pede confirmação; recusar mantém a pessoa na tela.
    await page.getByLabel('Telefone').fill('(11) 95555-4444');
    page.once('dialog', (dialogo) => void dialogo.dismiss());
    await menu.getByRole('link', { name: 'Painel' }).click();
    await expect(page).toHaveURL(/\/configuracoes$/);
    page.once('dialog', (dialogo) => void dialogo.accept());
    await menu.getByRole('link', { name: 'Painel' }).click();
    await expect(page).toHaveURL(/\/$/);
});

test('o primeiro campo com erro recebe o foco', async ({ page }) => {
    await entrar(page, USUARIOS.proprietarioZe);
    await page.goto('/configuracoes');
    await page.getByLabel('Nome da loja').fill(' ');
    await page.getByRole('button', { name: 'Salvar configurações' }).click();
    await expect(page.getByText('Informe o nome da loja.')).toBeVisible();
    await expect(page.getByLabel('Nome da loja')).toBeFocused();
});

test('quem não é proprietário não vê Configurações no menu', async ({ page }) => {
    await entrar(page, USUARIOS.vendedorZe);
    const menu = page.getByRole('navigation', { name: 'Menu principal' });
    await expect(menu.getByRole('link', { name: 'PDV', exact: true })).toBeVisible();
    await expect(menu.getByRole('link', { name: 'Configurações' })).toHaveCount(0);
});

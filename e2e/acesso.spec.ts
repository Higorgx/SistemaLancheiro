import { expect, test } from './base';

import { abrirMenuDaPessoa, entrarPelaTela, NOMES, sair, SENHA, USUARIOS } from './ajuda';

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
    await entrarPelaTela(page, USUARIOS.contador, SENHA);

    await expect(page).toHaveURL(/\/lojas$/);
    await expect(page.getByRole('heading', { name: 'Em qual loja você vai trabalhar?' })).toBeVisible();
    await page.getByRole('button', { name: 'Lancheria do Zé' }).click();

    await expect(page).toHaveURL(/\/$/);
    await abrirMenuDaPessoa(page, NOMES.contador);
    await expect(page.getByRole('menu')).toContainText('Perfil nesta loja: Contador');
    await page.keyboard.press('Escape');

    // Troca de loja na própria barra, com aviso rápido.
    const loja = page.getByRole('button', { name: 'Loja: Lancheria do Zé' });
    await loja.click();
    await page.getByRole('menuitemradio', { name: 'Hamburgueria Centro' }).click();
    await expect(page.getByRole('button', { name: 'Loja: Hamburgueria Centro' })).toBeVisible();
    await expect(page.getByText('Loja trocada para Hamburgueria Centro.', { exact: true })).toBeVisible();

    await sair(page, NOMES.contador);
    await page.goto('/pdv');
    await expect(page).toHaveURL(/\/login$/);
});

test('o contador não vê o PDV no menu e o endereço responde sem permissão', async ({ page }) => {
    await entrarPelaTela(page, USUARIOS.contador, SENHA);
    await page.getByRole('button', { name: 'Lancheria do Zé' }).click();
    await expect(page).toHaveURL(/\/$/);

    const menu = page.getByRole('navigation', { name: 'Menu principal' });
    await expect(menu.getByRole('link', { name: 'Painel' })).toBeVisible();
    await expect(menu.getByRole('link', { name: 'PDV' })).toHaveCount(0);
    await expect(menu.getByRole('button', { name: 'Operação' })).toHaveCount(0);
    await expect(page.getByRole('link', { name: 'Abrir o PDV' })).toHaveCount(0);

    const resposta = await page.goto('/pdv');
    expect(resposta?.status()).toBe(403);
    await expect(page.getByRole('heading', { name: 'Sem permissão' })).toBeVisible();
});

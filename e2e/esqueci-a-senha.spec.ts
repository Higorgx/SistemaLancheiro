// Esqueci minha senha: o pedido do link tem retorno na tela e o botão espera antes de mandar de novo
// (pedido do usuário, 2026-12-10).

import { expect, test } from './base';

test('mandar o link mostra o retorno e segura o botão até poder mandar de novo', async ({ page }) => {
    await page.goto('/login');
    await page.getByRole('link', { name: 'Esqueci minha senha' }).click();
    await expect(page.getByRole('heading', { name: 'Esqueci minha senha' })).toBeVisible();

    await page.getByLabel('E-mail').first().fill('proprietario@lancheriadoze.test');
    await page.getByRole('button', { name: 'Mandar link por e-mail' }).click();

    await expect(page.getByRole('status').filter({ hasText: 'o link chega em instantes' })).toBeVisible();
    // O aviso do servidor também aparece, mesmo fora da moldura da loja.
    await expect(page.getByText('Se o e-mail tiver conta, mandamos um link').first()).toBeVisible();
    const deNovo = page.getByRole('button', { name: /Mandar de novo em \d+ s/ });
    await expect(deNovo).toBeDisabled();
});

// A região dos avisos fica dentro da placa: fora dela, virava a primeira coluna da grade e empurrava
// a placa para a direita e o formulário para baixo da tela.
test('telas de entrada: placa à esquerda e formulário à direita, no topo da tela', async ({ page }) => {
    await page.setViewportSize({ width: 1600, height: 900 });
    for (const tela of ['/login', '/cadastro', '/esqueci-a-senha']) {
        await page.goto(tela);
        const placa = (await page.getByText('Lancheiro', { exact: true }).first().boundingBox())!;
        const formulario = (await page.locator('main').boundingBox())!;
        expect(placa.x, tela).toBeLessThan(formulario.x);
        expect(formulario.y, tela).toBe(0);
    }
});

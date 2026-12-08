import { expect, test } from '@playwright/test';

test('a aplicação abre no navegador sem erro de script', async ({ page }) => {
    const erros: string[] = [];
    page.on('pageerror', (erro) => erros.push(erro.message));

    const resposta = await page.goto('/');

    expect(resposta?.status()).toBe(200);
    await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
    expect(erros).toEqual([]);
});

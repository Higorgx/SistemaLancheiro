import { expect, type Page } from '@playwright/test';

/** Senha dos usuários de demonstração (database/seeders/mod.rs). */
export const SENHA = 'lancheiro123';

export const USUARIOS = {
    vendedorZe: 'vendedor@lancheriadoze.test',
    contador: 'contador@lancheiro.test',
};

export async function entrar(page: Page, email: string, senha = SENHA) {
    await page.goto('/login');
    await page.getByLabel('E-mail').fill(email);
    await page.getByLabel('Senha').fill(senha);
    await page.getByRole('button', { name: 'Entrar' }).click();
    await expect(page).not.toHaveURL(/\/login$/);
}

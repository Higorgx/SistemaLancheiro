import { expect, type Page } from '@playwright/test';

/** Senha dos usuários de demonstração (database/seeders/mod.rs). */
export const SENHA = 'lancheiro123';

export const USUARIOS = {
    proprietarioZe: 'proprietario@lancheriadoze.test',
    vendedorZe: 'vendedor@lancheriadoze.test',
    contador: 'contador@lancheiro.test',
};

/** Nomes das pessoas de demonstração (database/seeders/mod.rs). */
export const NOMES = {
    proprietarioZe: 'José Almeida',
    vendedorZe: 'Bruno Lima',
    contador: 'Carla Mendes',
};

/** Abre o menu da pessoa na barra superior. */
export async function abrirMenuDaPessoa(page: Page, nome: string) {
    await page.getByRole('button', { name: new RegExp(nome) }).click();
}

/** Sai pelo menu da pessoa. */
export async function sair(page: Page, nome: string) {
    await abrirMenuDaPessoa(page, nome);
    await page.getByRole('menuitem', { name: 'Sair' }).click();
    await expect(page).toHaveURL(/\/login$/);
}

export async function entrar(page: Page, email: string, senha = SENHA) {
    await page.goto('/login');
    await page.getByLabel('E-mail').fill(email);
    await page.getByLabel('Senha').fill(senha);
    await page.getByRole('button', { name: 'Entrar' }).click();
    await expect(page).not.toHaveURL(/\/login$/);
}

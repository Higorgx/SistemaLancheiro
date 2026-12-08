import type { Cookie } from '@playwright/test';

import { expect, type Page } from './base';

/** Senha dos usuários de demonstração (database/seeders/mod.rs). */
export const SENHA = 'lancheiro123';

export const USUARIOS = {
    proprietarioZe: 'proprietario@lancheriadoze.test',
    /** Loja sem cardápio de exemplo (o seeder só dá produtos à Lancheria do Zé). */
    proprietarioCentro: 'proprietario@hamburgueriacentro.test',
    vendedorZe: 'vendedor@lancheriadoze.test',
    gerenteZe: 'gerente@lancheriadoze.test',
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

/** Entra pela tela de login. Só os testes do próprio login usam direto; os demais usam `entrar`. */
export async function entrarPelaTela(page: Page, email: string, senha = SENHA) {
    await page.goto('/login');
    await page.getByLabel('E-mail').fill(email);
    await page.getByLabel('Senha').fill(senha);
    await page.getByRole('button', { name: 'Entrar' }).click();
    await expect(page).not.toHaveURL(/\/login$/);
}

/** Sessão de cada pessoa neste processo do Playwright (cada processo tem o próprio servidor e banco). */
const sessoes = new Map<string, { cookies: Cookie[]; destino: string }>();

/**
 * Entra como a pessoa: pela tela na primeira vez neste processo e, depois, com a sessão guardada,
 * voltando à página em que o login deixou. Sessão encerrada (por `sair`, por exemplo) leva de novo à
 * tela de login. Quem tem mais de uma loja escolhe a loja na sessão, então sempre passa pela tela.
 */
export async function entrar(page: Page, email: string, senha = SENHA) {
    const guardada = sessoes.get(email);
    if (guardada) {
        await page.context().clearCookies();
        await page.context().addCookies(guardada.cookies);
        await page.goto(guardada.destino);
        if (!page.url().endsWith('/login')) return;
        sessoes.delete(email);
    }
    await entrarPelaTela(page, email, senha);
    const destino = new URL(page.url()).pathname;
    if (destino !== '/lojas') sessoes.set(email, { cookies: await page.context().cookies(), destino });
}

/** Loja ativa e pessoa da página aberta por navegação completa (lidas do `data-page` inicial). */
export const sessaoDaPagina = (page: Page) =>
    page.evaluate(() => {
        const { auth } = (
            JSON.parse(document.querySelector('script[data-page="app"]')!.textContent!) as {
                props: { auth: { loja: { id: number }; usuario: { id: number } } };
            }
        ).props;
        return { loja: auth.loja.id, usuario: auth.usuario.id };
    });

/** Grava um evento pendente na fila local, como o PDV fará ao registrar uma venda sem internet. */
export async function gravarPendente(page: Page, evento: Record<string, unknown> = {}) {
    const completo = {
        id: await page.evaluate(() => crypto.randomUUID()),
        ...(await sessaoDaPagina(page)),
        tipo: 'venda_registrada',
        aparelho: 'aparelho-teste',
        sequencia: 1,
        estado: 'pendente',
        criado_em: new Date().toISOString(),
        dados: {},
        ...evento,
    };
    await page.evaluate(
        (evento) =>
            new Promise<void>((resolver, rejeitar) => {
                const pedido = indexedDB.open('lancheiro', 1);
                pedido.onsuccess = () => {
                    const transacao = pedido.result.transaction('eventos', 'readwrite');
                    transacao.objectStore('eventos').put(evento);
                    transacao.oncomplete = () => resolver();
                    transacao.onerror = () => rejeitar(transacao.error);
                };
                pedido.onerror = () => rejeitar(pedido.error);
            }),
        completo,
    );
    return completo;
}

/** Abre o caixa deste aparelho (H36), se ainda não estiver aberto. */
export async function abrirCaixa(page: Page) {
    await page.goto('/caixa');
    await expect(page.getByRole('heading', { level: 1, name: 'Caixa' })).toBeVisible();
    const abrir = page.getByRole('button', { name: 'Abrir caixa' });
    if (await abrir.isVisible()) {
        await page.getByLabel('Valor inicial (R$)').fill('0');
        await abrir.click();
    }
    await expect(page.getByRole('region', { name: 'Caixa deste aparelho' })).toBeVisible();
}

/** Recebe o pedido em dinheiro no valor exato: F9 abre o pagamento e F9 de novo conclui (H38). */
export async function receberEmDinheiro(page: Page, total: string | RegExp = /^F9 Receber/) {
    const receber = page.getByRole('button', { name: typeof total === 'string' ? `F9 Receber ${total}` : total });
    await receber.click();
    await expect(page.getByRole('region', { name: 'Pagamento' })).toBeVisible();
    await receber.click();
}

/**
 * Cria uma loja só deste teste, pelo cadastro, com uma categoria e um produto, e deixa a dona
 * logada nela. Teste novo de navegador roda assim, sem depender do que outros testes fazem na
 * Lancheria do Zé (C-011).
 */
export async function lojaPropria(page: Page, produto = { nome: 'Refrigerante lata', preco: '7,00' }) {
    const marca = `${Date.now()}-${Math.floor(Math.random() * 1e6)}`;
    const email = `dona-${marca}@lojapropria.test`;
    await page.context().clearCookies();
    await page.goto('/cadastro');
    await page.getByLabel('Seu nome').fill('Dona da Loja Própria');
    await page.getByLabel('E-mail').fill(email);
    await page.getByLabel('Senha').fill('senha-da-loja');
    await page.getByLabel('Nome da loja').fill(`Loja ${marca}`);
    await page.getByRole('button', { name: 'Criar loja' }).click();
    await expect(page.getByRole('heading', { name: 'Painel' })).toBeVisible();

    await page.goto('/categorias');
    await page.getByLabel('Nome da categoria').fill('Bebidas');
    await page.getByRole('button', { name: 'Criar categoria' }).click();
    await expect(page.getByLabel('Nome da categoria')).toHaveValue('');

    await page.goto('/produtos');
    const novo = page.getByRole('region', { name: 'Novo produto' });
    await novo.getByLabel('Categoria').selectOption({ label: 'Bebidas' });
    await novo.getByLabel('Nome').fill(produto.nome);
    await novo.getByLabel('Preço (R$)').fill(produto.preco);
    await novo.getByRole('button', { name: 'Criar produto' }).click();
    await expect(novo.getByLabel('Nome')).toHaveValue('');
    return { email };
}

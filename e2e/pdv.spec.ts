// Fase 4: PDV de balcão (H31 a H35).

import { expect, test } from '@playwright/test';

import { entrar, sessaoDaPagina, USUARIOS } from './ajuda';

test('H31: busca e categorias filtram o catálogo guardado no aparelho; produto simples entra na comanda e indisponível fica desativado', async ({
    page,
    context,
}) => {
    await entrar(page, USUARIOS.vendedorZe);
    await page.goto('/pdv');
    const produtos = page.getByRole('list', { name: 'Produtos' });
    await expect(produtos.getByRole('button', { name: /^X-Salada/ })).toBeVisible();

    // O catálogo fica no aparelho: sem internet, a busca e as categorias continuam filtrando.
    const { loja } = await sessaoDaPagina(page);
    const guardado = await page.evaluate((id) => localStorage.getItem(`lancheiro:catalogo:${id}`), loja);
    expect(JSON.parse(guardado ?? '{}').produtos.length).toBeGreaterThan(0);
    await context.setOffline(true);

    // CA1: a busca por nome procura em todas as categorias, sem acento e sem maiúscula.
    await page.getByLabel('Buscar produto ou código').fill('pudim');
    await expect(produtos.getByRole('button')).toHaveCount(1);
    await expect(produtos.getByRole('button', { name: /^Pudim/ })).toBeVisible();
    await page.getByLabel('Buscar produto ou código').fill('xyz');
    await expect(page.getByText('Nenhum produto encontrado.')).toBeVisible();
    await page.getByLabel('Buscar produto ou código').fill('');

    // CA1: a categoria filtra a grade.
    const categorias = page.getByRole('group', { name: 'Categorias' });
    await categorias.getByRole('button', { name: 'Bebidas' }).click();
    await expect(categorias.getByRole('button', { name: 'Bebidas' })).toHaveAttribute('aria-pressed', 'true');
    await expect(produtos.getByRole('button', { name: /^Refrigerante lata/ })).toBeVisible();
    await expect(produtos.getByRole('button', { name: /^X-Salada/ })).toHaveCount(0);

    // CA2: produto sem opções entra na comanda na hora; tocar de novo soma a quantidade.
    const pedido = page.getByRole('region', { name: 'Pedido em aberto' });
    await produtos.getByRole('button', { name: /^Refrigerante lata/ }).click();
    await expect(pedido.getByRole('listitem').filter({ hasText: 'Refrigerante lata' })).toContainText('R$ 7,00');
    await produtos.getByRole('button', { name: /^Refrigerante lata/ }).click();
    await expect(pedido.getByRole('listitem').filter({ hasText: 'Refrigerante lata' })).toContainText('R$ 14,00');
    await expect(page.getByRole('button', { name: 'F9 Receber R$ 14,00' })).toBeVisible();

    // CA3: indisponível aparece desativado, com o motivo.
    await categorias.getByRole('button', { name: 'Todos' }).click();
    const milkshake = produtos.getByRole('button', { name: /^Milkshake/ });
    await expect(milkshake).toBeDisabled();
    await expect(milkshake).toContainText('Indisponível');

    await pedido.getByRole('button', { name: 'Tirar Refrigerante lata' }).click();
    await expect(pedido.getByText('Nenhum item no pedido.')).toBeVisible();
    await context.setOffline(false);
});

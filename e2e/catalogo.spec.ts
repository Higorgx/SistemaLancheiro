// Fase 3: cadastro do catálogo pela tela (H26, H27).

import { expect, test } from '@playwright/test';

import { entrar, USUARIOS } from './ajuda';

test('H27: o dono cadastra produto com preço em reais e o deixa indisponível', async ({ page }) => {
    const nome = `X-Frango ${Date.now()}`;
    await entrar(page, USUARIOS.proprietarioZe);
    await page.goto('/produtos');
    await expect(page.getByRole('heading', { level: 2, name: 'Lanches' })).toBeVisible();

    const novo = page.getByRole('region', { name: 'Novo produto' });
    await novo.getByLabel('Categoria').selectOption({ label: 'Lanches' });
    await novo.getByLabel('Nome').fill(nome);
    await novo.getByLabel('Preço (R$)').fill('27,50');
    await novo.getByRole('button', { name: 'Criar produto' }).click();

    const lista = page.getByRole('region', { name: 'Produtos por categoria' });
    const linha = lista.getByRole('listitem').filter({ hasText: nome });
    await expect(linha).toContainText('R$ 27,50');
    await expect(novo.getByLabel('Nome')).toHaveValue('');

    await linha.getByRole('link').click();
    await expect(page.getByRole('heading', { level: 1, name: nome })).toBeVisible();
    await page.getByLabel('Disponível para venda').uncheck();
    await page.getByRole('button', { name: 'Salvar produto' }).click();
    await expect(page.getByRole('button', { name: 'Salvar produto' })).toBeDisabled();
    await page.getByRole('navigation', { name: 'Caminho' }).getByRole('link', { name: 'Produtos' }).click();
    await expect(lista.getByRole('listitem').filter({ hasText: nome })).toContainText('Indisponível');

    // Preço que não é número volta com o erro no campo.
    await novo.getByLabel('Nome').fill(`${nome} 2`);
    await novo.getByLabel('Preço (R$)').fill('vinte');
    await novo.getByRole('button', { name: 'Criar produto' }).click();
    await expect(novo.getByText('Informe o preço.')).toBeVisible();
    await expect(novo.getByLabel('Preço (R$)')).toBeFocused();
});

test('H26: o vendedor vê as categorias e os produtos sem formulário de edição', async ({ page }) => {
    await entrar(page, USUARIOS.vendedorZe);
    await page.goto('/categorias');
    await expect(page.getByRole('listitem').filter({ hasText: 'Lanches' })).toBeVisible();
    await expect(page.getByRole('heading', { name: 'Nova categoria' })).toHaveCount(0);
    await page.goto('/produtos');
    await expect(
        page
            .getByRole('region', { name: 'Produtos por categoria' })
            .getByRole('listitem')
            .filter({ hasText: /^X-Burger/ }),
    ).toContainText('R$ 25,00');
    await expect(page.getByRole('heading', { name: 'Novo produto' })).toHaveCount(0);
});

test('H28: o dono monta grupos com opção obrigatória e adicional pago', async ({ page }) => {
    await entrar(page, USUARIOS.proprietarioZe);
    await page.goto('/produtos');
    await page
        .getByRole('region', { name: 'Produtos por categoria' })
        .getByRole('link', { name: /X-Bacon/ })
        .click();
    await expect(page.getByRole('heading', { level: 1, name: 'X-Bacon' })).toBeVisible();

    await page.getByRole('button', { name: 'Adicionar grupo de opções' }).click();
    await page.getByLabel('Nome do grupo').fill('Pão');
    await page.getByLabel('Mínimo de escolhas').fill('1');
    await page.getByLabel('Máximo de escolhas').fill('1');
    await page.getByRole('button', { name: 'Adicionar opção' }).click();
    await page.getByLabel('Nome da opção 1', { exact: true }).fill('Brioche');
    await page.getByLabel('Preço da opção 1 (R$)').fill('2,50');
    await page.getByRole('button', { name: 'Adicionar opção' }).click();
    await page.getByLabel('Nome da opção 2', { exact: true }).fill('Tradicional');
    await page.getByRole('button', { name: 'Criar grupo' }).click();

    const grupos = page.getByRole('region', { name: 'Adicionais e opções' });
    const pao = grupos.getByRole('listitem').filter({ hasText: 'Pão' });
    await expect(pao).toContainText('obrigatório, escolher 1');
    await expect(pao).toContainText('Brioche (+R$ 2,50), Tradicional');

    // Produto disponível não aceita grupo obrigatório sem opções: o erro aparece no formulário.
    await page.getByRole('button', { name: 'Adicionar grupo de opções' }).click();
    await page.getByLabel('Nome do grupo').fill('Molho');
    await page.getByLabel('Mínimo de escolhas').fill('1');
    await page.getByRole('button', { name: 'Criar grupo' }).click();
    await expect(page.getByText(/O produto está disponível e ficaria com este grupo inválido/)).toBeVisible();
    await expect(page.getByLabel('Mínimo de escolhas')).toBeFocused();
});

test('H29: o dono monta um combo com item fixo e escolha de bebida e o deixa disponível', async ({ page }) => {
    const nome = `Combo Bacon ${Date.now()}`;
    await entrar(page, USUARIOS.proprietarioZe);
    await page.goto('/produtos');
    const novo = page.getByRole('region', { name: 'Novo produto' });
    await novo.getByLabel('Categoria').selectOption({ label: 'Lanches' });
    await novo.getByLabel('Nome').fill(nome);
    await novo.getByLabel('Preço (R$)').fill('41,00');
    await novo.getByLabel(/É um combo/).check();
    await novo.getByRole('button', { name: 'Criar produto' }).click();

    await expect(page.getByRole('heading', { level: 1, name: nome })).toBeVisible();
    await expect(page.getByText('O combo ainda não tem itens nem escolhas.')).toBeVisible();

    const itens = page.getByRole('region', { name: 'Itens do combo' });
    await itens.getByRole('button', { name: 'Adicionar item' }).click();
    await itens.getByRole('combobox', { name: /^Item 1/ }).selectOption({ label: 'X-Bacon' });
    await itens.getByRole('button', { name: 'Salvar itens' }).click();
    await expect(page.getByText('O combo ainda não tem itens nem escolhas.')).toHaveCount(0);

    await page.getByRole('button', { name: 'Adicionar escolha' }).click();
    await page.getByLabel('Nome do grupo').fill('Bebida');
    await page.getByLabel('Mínimo de escolhas').fill('1');
    await page.getByRole('button', { name: 'Adicionar opção' }).click();
    await page.getByLabel('Produto da opção 1').selectOption({ label: 'Refrigerante lata' });
    await page.getByRole('button', { name: 'Adicionar opção' }).click();
    await page.getByLabel('Produto da opção 2').selectOption({ label: 'Suco natural' });
    await page.getByLabel('Acréscimo da opção 2 (R$)').fill('2,00');
    await page.getByRole('button', { name: 'Criar grupo' }).click();
    const bebida = page
        .getByRole('region', { name: 'Escolhas do combo' })
        .getByRole('listitem')
        .filter({ hasText: 'Bebida' });
    await expect(bebida).toContainText('Refrigerante lata, Suco natural (+R$ 2,00)');

    await page.getByLabel('Disponível para venda').check();
    await page.getByRole('button', { name: 'Salvar produto' }).click();
    await expect(page.getByRole('button', { name: 'Salvar produto' })).toBeDisabled();
    await page.goto('/produtos');
    const linha = page
        .getByRole('region', { name: 'Produtos por categoria' })
        .getByRole('listitem')
        .filter({ hasText: nome });
    await expect(linha).toContainText('Combo');
    await expect(linha).not.toContainText('Indisponível');
});

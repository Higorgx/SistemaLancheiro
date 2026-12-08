import { expect, test } from '@playwright/test';

import { entrar, USUARIOS } from './ajuda';

test.describe('base visual', () => {
    test('a fonte Archivo vem do próprio servidor, sem nenhum endereço externo', async ({ page, baseURL }) => {
        const externos: string[] = [];
        const fontes: string[] = [];
        page.on('request', (requisicao) => {
            const url = requisicao.url();
            if (!url.startsWith(baseURL!) && !url.startsWith('data:')) externos.push(url);
            if (url.endsWith('.woff2')) fontes.push(url);
        });

        await page.goto('/login');
        await page.evaluate(() => document.fonts.ready);

        expect(externos).toEqual([]);
        expect(fontes.length).toBeGreaterThan(0);
        expect(fontes.every((url) => url.startsWith(`${baseURL}/build/assets/`))).toBe(true);
        const fonte = await page.evaluate(() => getComputedStyle(document.body).fontFamily);
        expect(fonte).toContain('Archivo Variable');
        expect(await page.evaluate(() => document.fonts.check('16px "Archivo Variable"'))).toBe(true);
    });

    test('o PDV mostra o trilho com loja, conexão, vendas a sincronizar e operador, nesta ordem', async ({
        page,
        context,
    }) => {
        await entrar(page, USUARIOS.vendedorZe);
        await page.goto('/pdv');

        const trilho = page.getByRole('banner', { name: 'Trilho' });
        await expect(trilho).toBeVisible();
        await expect(trilho.locator('p')).toHaveText([
            'Lancheria do Zé',
            'Online',
            '0 vendas a sincronizar',
            'Operador: Vendedor da Lancheria do Zé',
        ]);

        await context.setOffline(true);
        await expect(trilho.locator('[data-conexao]')).toHaveText('Sem internet');
        await context.setOffline(false);
        await expect(trilho.locator('[data-conexao]')).toHaveText('Online');
    });

    test('a retaguarda tem o menu com a página atual marcada', async ({ page }) => {
        await entrar(page, USUARIOS.vendedorZe);
        await page.goto('/');

        const menu = page.getByRole('navigation', { name: 'Menu principal' });
        await expect(menu).toBeVisible();
        await expect(menu.getByRole('link', { name: 'Painel' })).toHaveAttribute('aria-current', 'page');
        await expect(page.getByRole('heading', { level: 1, name: 'Painel' })).toBeVisible();
        await expect(page.getByRole('banner', { name: 'Trilho' })).toHaveCount(0);
    });

    test('painel e PDV têm a mesma barra e o mesmo menu lateral; o PDV acrescenta o trilho', async ({ page }) => {
        await entrar(page, USUARIOS.vendedorZe);
        const menu = page.getByRole('navigation', { name: 'Menu principal' });
        const botao = page.getByRole('button', { name: 'Menu' });

        await page.goto('/');
        await expect(botao).toHaveAttribute('aria-expanded', 'true');
        await menu.getByRole('link', { name: 'PDV' }).click();
        await expect(page).toHaveURL(/\/pdv$/);
        await expect(menu.getByRole('link', { name: 'PDV' })).toHaveAttribute('aria-current', 'page');
        await expect(page.getByRole('banner', { name: 'Trilho' })).toBeVisible();
        await expect(page.getByRole('button', { name: 'Sair' })).toBeVisible();

        // Fechado no computador, continua fechado na próxima tela.
        await botao.click();
        await expect(menu).toBeHidden();
        await page.goto('/');
        await expect(menu).toBeHidden();
        await botao.click();
        await menu.getByRole('link', { name: 'Painel' }).click();
        await expect(page).toHaveURL(/\/$/);

        await page.getByRole('button', { name: 'Sair' }).click();
        await expect(page).toHaveURL(/\/login$/);
    });

    test('no celular o menu lateral abre por cima, fecha e leva às páginas', async ({ page }) => {
        await page.setViewportSize({ width: 390, height: 760 });
        await entrar(page, USUARIOS.vendedorZe);
        await page.goto('/');

        const botao = page.getByRole('button', { name: 'Menu' });
        const menu = page.getByRole('navigation', { name: 'Menu principal' });
        await expect(botao).toHaveAttribute('aria-expanded', 'false');
        await expect(menu).toBeHidden();
        await expect(page.getByRole('button', { name: 'Sair' })).toBeVisible();

        await botao.click();
        await expect(menu.getByRole('link', { name: 'PDV' })).toBeVisible();
        await page.getByRole('button', { name: 'Fechar', exact: true }).click();
        await expect(menu).toBeHidden();

        await botao.click();
        await expect(page.getByRole('button', { name: 'Fechar', exact: true })).toBeFocused();
        await page.keyboard.press('Escape');
        await expect(menu).toBeHidden();
        await expect(botao).toBeFocused();

        await botao.click();
        await menu.getByRole('link', { name: 'PDV' }).click();
        await expect(page).toHaveURL(/\/pdv$/);
        await expect(menu).toBeHidden();
    });

    test('os componentes base aparecem no PDV com um só botão principal', async ({ page }) => {
        await entrar(page, USUARIOS.vendedorZe);
        await page.goto('/pdv');

        await expect(page.getByLabel('Buscar produto ou código')).toBeVisible();
        const pedido = page.getByRole('region', { name: 'Pedido em aberto' });
        await expect(pedido).toHaveClass(/comanda/);
        await expect(pedido.getByText('Nenhum item no pedido.')).toBeVisible();

        await expect(page.locator('[data-variante="principal"]')).toHaveCount(1);
        await expect(page.getByRole('button', { name: 'F9 Receber 0,00' })).toHaveAttribute(
            'data-variante',
            'principal',
        );
        await expect(page.getByRole('button', { name: 'F2 Dinheiro' })).toHaveAttribute('data-variante', 'secundario');
        await expect(page.getByRole('button', { name: 'Cancelar pedido' })).toHaveAttribute(
            'data-variante',
            'destrutivo',
        );

        const principal = page.locator('[data-variante="principal"]');
        expect(await principal.evaluate((botao) => getComputedStyle(botao).backgroundColor)).toBe('rgb(242, 183, 5)');
        const destrutivo = page.getByRole('button', { name: 'Cancelar pedido' });
        expect(await destrutivo.evaluate((botao) => getComputedStyle(botao).color)).toBe('rgb(200, 40, 30)');
    });

    test('a página de erro explica em português e oferece o caminho de volta', async ({ page }) => {
        const resposta = await page.goto('/endereco-que-nao-existe');

        expect(resposta?.status()).toBe(404);
        await expect(page.getByRole('heading', { name: 'Página não encontrada' })).toBeVisible();
        await expect(page.getByRole('status')).toContainText('O endereço não existe');
        await expect(page.getByRole('link', { name: 'Voltar ao painel' })).toBeVisible();
    });
});

test('quem usa teclado pula direto para o conteúdo', async ({ page }) => {
    await entrar(page, USUARIOS.vendedorZe);
    await page.goto('/pdv');

    await page.keyboard.press('Tab');
    const pular = page.getByRole('link', { name: 'Pular para o conteúdo' });
    await expect(pular).toBeFocused();
    await expect(pular).toBeVisible();
    await expect(page.locator('main#conteudo')).toHaveCount(1);
});

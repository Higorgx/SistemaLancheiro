import { expect, test } from './base';

import { entrar, gravarPendente, lojaPropria, NOMES, sair, USUARIOS } from './ajuda';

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

    test('o PDV mostra o trilho com o menu, loja, conexão, vendas a sincronizar e operador, nesta ordem', async ({
        page,
        context,
    }) => {
        await entrar(page, USUARIOS.vendedorZe);
        await page.goto('/pdv');

        const trilho = page.getByRole('banner', { name: 'Trilho' });
        await expect(trilho).toBeVisible();
        await expect(trilho.getByRole('button', { name: 'Menu' })).toBeVisible();
        await expect(trilho.locator('p')).toHaveText([
            'Lancheria do Zé',
            'Online',
            '0 vendas a sincronizar',
            `Operador: ${NOMES.vendedorZe}`,
        ]);

        await context.setOffline(true);
        await expect(trilho.locator('[data-conexao]')).toHaveText('Sem internet');
        await context.setOffline(false);
        await expect(trilho.locator('[data-conexao]')).toHaveText('Online');
    });

    test('a retaguarda tem barra superior, menu lateral com a página atual marcada e cabeçalho', async ({ page }) => {
        await entrar(page, USUARIOS.vendedorZe);
        await page.goto('/');

        const menu = page.getByRole('navigation', { name: 'Menu principal' });
        await expect(menu).toBeVisible();
        await expect(menu.getByRole('link', { name: 'Painel' })).toHaveAttribute('aria-current', 'page');
        // Os grupos começam fechados; só abre o da tela atual (o Painel não tem grupo).
        await expect(menu.getByRole('button', { name: 'Operação' })).toHaveAttribute('aria-expanded', 'false');
        await expect(page.getByRole('heading', { level: 1, name: 'Painel' })).toBeVisible();
        await expect(page.getByRole('radiogroup', { name: 'Tema' })).toBeVisible();
        await expect(page.getByRole('button', { name: new RegExp(NOMES.vendedorZe) })).toBeVisible();
        await expect(page.getByRole('banner', { name: 'Trilho' })).toHaveCount(0);
        await expect(page).toHaveTitle('Painel - Lancheiro');

        // O grupo abre e fecha; um grupo aberto por vez.
        await expect(menu.getByRole('link', { name: 'PDV' })).toBeHidden();
        await menu.getByRole('button', { name: 'Operação' }).click();
        await expect(menu.getByRole('link', { name: 'PDV' })).toBeVisible();
        await menu.getByRole('button', { name: 'Pedidos' }).click();
        await expect(menu.getByRole('button', { name: 'Operação' })).toHaveAttribute('aria-expanded', 'false');
        await expect(menu.getByRole('link', { name: 'PDV' })).toBeHidden();
    });

    test('o menu lateral recolhe até os ícones e a escolha fica guardada para a pessoa', async ({ page }) => {
        await entrar(page, USUARIOS.vendedorZe);
        await page.goto('/');
        const lateral = page.locator('#menu-lateral');
        const botao = page.getByRole('button', { name: 'Menu', exact: true });

        await expect(botao).toHaveAttribute('aria-expanded', 'true');
        await botao.click();
        await expect(botao).toHaveAttribute('aria-expanded', 'false');
        await expect(lateral).toHaveAttribute('data-recolhido', 'true');
        // Recolhido, o item continua com nome acessível e mostra a dica.
        const pdv = lateral.getByRole('link', { name: 'PDV' });
        await pdv.hover();
        await expect(page.getByRole('tooltip', { name: 'PDV' })).toBeVisible();

        await page.reload();
        await expect(lateral).toHaveAttribute('data-recolhido', 'true');

        // Outra pessoa no mesmo aparelho começa com o menu aberto.
        await sair(page, NOMES.vendedorZe);
        await entrar(page, USUARIOS.proprietarioZe);
        await expect(page.locator('#menu-lateral')).not.toHaveAttribute('data-recolhido');
    });

    test('o PDV é modo de operação: sem barra e sem menu lateral; o trilho abre a mesma navegação', async ({
        page,
    }) => {
        await entrar(page, USUARIOS.vendedorZe);
        await page.goto('/');
        const menu = page.getByRole('navigation', { name: 'Menu principal' });
        await menu.getByRole('button', { name: 'Operação' }).click();
        await menu.getByRole('link', { name: 'PDV', exact: true }).click();
        await expect(page).toHaveURL(/\/pdv$/);

        await expect(page.locator('#menu-lateral')).toHaveCount(0);
        await expect(page.getByRole('navigation', { name: 'Menu principal' })).toHaveCount(0);
        await expect(page.getByLabel('Buscar produto')).toBeFocused();

        const abrir = page.getByRole('banner', { name: 'Trilho' }).getByRole('button', { name: 'Menu' });
        await abrir.click();
        const gaveta = page.getByRole('dialog', { name: 'Lancheiro' });
        await expect(gaveta).toBeVisible();
        await expect(gaveta.getByRole('link', { name: 'PDV' })).toHaveAttribute('aria-current', 'page');
        await expect(gaveta.getByRole('radiogroup', { name: 'Tema' })).toBeVisible();
        await expect(gaveta.getByRole('button', { name: 'Sair' })).toBeVisible();

        await gaveta.getByRole('link', { name: 'Painel' }).click();
        await expect(page).toHaveURL(/\/$/);
        await expect(gaveta).toBeHidden();
        await expect(page.getByRole('heading', { level: 1, name: 'Painel' })).toBeVisible();
    });

    test('no celular o menu vira gaveta: abre por cima, fecha com Esc e leva às páginas', async ({ page }) => {
        await page.setViewportSize({ width: 390, height: 760 });
        await entrar(page, USUARIOS.vendedorZe);
        await page.goto('/');

        const botao = page.getByRole('button', { name: 'Menu', exact: true });
        const gaveta = page.getByRole('dialog', { name: 'Lancheiro' });
        await expect(botao).toHaveAttribute('aria-expanded', 'false');
        await expect(page.locator('#menu-lateral')).toBeHidden();

        await botao.click();
        await gaveta.getByRole('button', { name: 'Operação' }).click();
        await expect(gaveta.getByRole('link', { name: 'PDV' })).toBeVisible();
        await gaveta.getByRole('button', { name: 'Fechar', exact: true }).click();
        await expect(gaveta).toBeHidden();
        await expect(botao).toBeFocused();

        await botao.click();
        await expect(gaveta).toBeVisible();
        await page.keyboard.press('Escape');
        await expect(gaveta).toBeHidden();
        await expect(botao).toBeFocused();

        await botao.click();
        await gaveta.getByRole('button', { name: 'Operação' }).click();
        await gaveta.getByRole('link', { name: 'PDV' }).click();
        await expect(page).toHaveURL(/\/pdv$/);
        await expect(gaveta).toBeHidden();
    });

    test('os componentes base aparecem no PDV com um só botão principal', async ({ page }) => {
        await entrar(page, USUARIOS.vendedorZe);
        await page.goto('/pdv');

        await expect(page.getByLabel('Buscar produto')).toBeVisible();
        const pedido = page.getByRole('region', { name: 'Pedido em aberto' });
        await expect(pedido).toHaveClass(/comanda/);
        await expect(pedido.getByText('Nenhum item no pedido.')).toBeVisible();
        await expect(pedido).toContainText('R$ 0,00');

        await expect(page.locator('[data-variante="principal"]')).toHaveCount(1);
        await expect(page.getByRole('button', { name: 'F9 Receber R$ 0,00' })).toHaveAttribute(
            'data-variante',
            'principal',
        );
        await expect(page.getByRole('button', { name: 'F2 Dinheiro' })).toHaveAttribute('data-variante', 'secundario');
        await expect(page.getByRole('button', { name: 'Cancelar pedido' })).toHaveAttribute(
            'data-variante',
            'destrutivo',
        );

        // Desativado continua reconhecível e legível: borda mostarda no principal, texto de apoio sem transparência.
        const principal = page.locator('[data-variante="principal"]');
        expect(await principal.evaluate((botao) => getComputedStyle(botao).borderTopColor)).toBe('rgb(242, 183, 5)');
        const destrutivo = page.getByRole('button', { name: 'Cancelar pedido' });
        expect(await destrutivo.evaluate((botao) => getComputedStyle(botao).color)).toBe('rgb(74, 87, 99)');
        expect(await destrutivo.evaluate((botao) => getComputedStyle(botao).opacity)).toBe('1');

        // A ação principal da retaguarda é mostarda.
        await page.goto('/');
        const abrir = page.getByRole('main').getByRole('link', { name: 'Abrir o PDV' }).first();
        expect(await abrir.evaluate((link) => getComputedStyle(link).backgroundColor)).toBe('rgb(242, 183, 5)');
    });

    test('selo e aviso aparecem no Painel com o estado em texto e a cor do tom', async ({ page }) => {
        // Loja nova: os primeiros passos somem depois da primeira venda, e outro teste pode vender no Zé.
        await lojaPropria(page);
        await page.goto('/');
        await page.route('**/sync/eventos', (rota) => rota.abort());
        await gravarPendente(page);

        // Abrir o caixa é o próximo passo; a primeira venda fica por fazer. A impressora não serve:
        // outros testes pareiam agente na mesma loja e ela passa a feita.
        const passo = page
            .getByRole('region', { name: 'Primeiros passos' })
            .getByRole('listitem')
            .filter({ hasText: 'Fazer a primeira venda' });
        const selo = passo.locator('[data-estado]');
        await expect(selo).toHaveText('Por fazer');
        await expect(selo).toHaveAttribute('data-estado', 'pendente');
        expect(await selo.evaluate((elemento) => getComputedStyle(elemento).borderTopStyle)).toBe('dashed');

        const aviso = page.getByRole('status').filter({ hasText: '1 venda a sincronizar neste aparelho.' });
        await expect(aviso).toHaveAttribute('data-tom', 'atencao');
        expect(await aviso.evaluate((elemento) => getComputedStyle(elemento).borderLeftColor)).toBe('rgb(242, 183, 5)');
    });

    test('a página de erro explica em português e oferece o caminho de volta', async ({ page }) => {
        const resposta = await page.goto('/endereco-que-nao-existe');

        expect(resposta?.status()).toBe(404);
        await expect(page.getByRole('heading', { name: 'Página não encontrada' })).toBeVisible();
        await expect(page.getByRole('status')).toContainText('O endereço não existe');
        await expect(page).toHaveTitle('Página não encontrada - Lancheiro');
        await expect(page.getByRole('link', { name: 'Voltar ao painel' })).toBeVisible();
    });
});

test('quem usa teclado pula direto para o conteúdo', async ({ page }) => {
    await entrar(page, USUARIOS.vendedorZe);
    await page.goto('/');

    await page.keyboard.press('Tab');
    const pular = page.getByRole('link', { name: 'Pular para o conteúdo' });
    await expect(pular).toBeFocused();
    await expect(pular).toBeVisible();
    await expect(page.locator('main#conteudo')).toHaveCount(1);
});

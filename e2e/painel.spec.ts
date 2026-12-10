// H18: instalar o aplicativo e painel inicial com estados (RF-01, RNF-15).

import { expect, test, type Page } from './base';

import { abrirCaixa, entrar, lojaPropria, receberEmDinheiro, USUARIOS } from './ajuda';

// O Chrome só oferece instalação com critérios que o teste não controla; o evento é simulado.
async function oferecerInstalacao(page: Page) {
    await page.evaluate(() => {
        const evento = new Event('beforeinstallprompt', { cancelable: true }) as Event & {
            prompt: () => Promise<void>;
        };
        evento.prompt = async () => {
            (window as unknown as { pediuInstalar: number }).pediuInstalar =
                ((window as unknown as { pediuInstalar?: number }).pediuInstalar ?? 0) + 1;
        };
        window.dispatchEvent(evento);
    });
}

test('CA1: o painel mostra "Instalar o Lancheiro" quando o navegador oferece e esconde depois de instalado', async ({
    page,
}) => {
    await entrar(page, USUARIOS.proprietarioZe);
    const botao = page.getByRole('main').getByRole('button', { name: 'Instalar o Lancheiro' });

    await oferecerInstalacao(page);
    await botao.click();
    await expect
        .poll(() => page.evaluate(() => (window as unknown as { pediuInstalar: number }).pediuInstalar))
        .toBe(1);
    await expect(botao).toHaveCount(0);

    await oferecerInstalacao(page);
    await expect(botao).toBeVisible();
    await page.evaluate(() => window.dispatchEvent(new Event('appinstalled')));
    await expect(botao).toHaveCount(0);
});

test('CA2: a loja sem produtos vê o nome da loja e o próximo passo', async ({ page }) => {
    await entrar(page, USUARIOS.proprietarioCentro);
    await expect(page.getByRole('main').getByText('Hamburgueria Centro', { exact: true })).toBeVisible();

    const primeiro = page.getByRole('region', { name: 'Primeiros passos' }).getByRole('listitem').first();
    await expect(primeiro).toContainText('Cadastrar o primeiro produto');
    await expect(primeiro.locator('[data-estado]')).toHaveText('Próximo passo');
    await expect(page.getByText('Próximo passo', { exact: true })).toHaveCount(1);
});

test('H110 e H112: os primeiros passos levam a cada tela e somem na primeira venda; os pedidos de hoje abrem a venda', async ({
    page,
}) => {
    await lojaPropria(page);
    await page.goto('/');
    const passos = page.getByRole('region', { name: 'Primeiros passos' });
    await expect(passos).toContainText('1 de 4 feitos');
    await expect(page.getByText('Nenhum pedido hoje.')).toBeVisible();
    // H112 CA2: loja nova não tem semana passada para comparar.
    await expect(page.locator('dl')).toContainText(/Sem comparação: \S+ passad[ao] não teve venda até esta hora\./);

    // CA2: o passo do caixa leva ao caixa e fica feito com o caixa aberto.
    await passos.getByRole('link', { name: 'Abrir o caixa' }).click();
    await expect(page).toHaveURL(/\/caixa$/);
    await abrirCaixa(page);
    await page.goto('/');
    await expect(passos).toContainText('2 de 4 feitos');
    await expect(passos.getByRole('listitem').filter({ hasText: 'Abrir o caixa' })).toContainText('Feito');
    await expect(passos.getByRole('link', { name: 'Configurar a impressora' })).toHaveAttribute('href', '/impressoras');

    await page.goto('/pdv');
    await page
        .getByRole('list', { name: 'Produtos' })
        .getByRole('button', { name: /^Refrigerante lata/ })
        .click();
    await receberEmDinheiro(page);
    await expect(page.getByText(/^Pedido [0-9A-F]{4}-\d{4} recebido\.$/)).toBeVisible();

    // CA1: a venda sobe sozinha; o painel lista o pedido e os primeiros passos somem.
    const pedidos = page.getByRole('list', { name: 'Pedidos de hoje' });
    await expect(async () => {
        await page.goto('/');
        await expect(pedidos.getByRole('link')).toHaveCount(1, { timeout: 1_000 });
    }).toPass();
    await expect(passos).toHaveCount(0);
    await expect(pedidos.getByRole('link')).toContainText('R$ 7,00');
    await pedidos.getByRole('link').click();
    await expect(page).toHaveURL(/\/vendas\/\d+$/);
});

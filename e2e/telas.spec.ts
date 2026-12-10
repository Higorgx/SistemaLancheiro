// H99: estrutura do aplicativo, temas, contraste e movimento (docs/design.md, 12 a 15).
// As capturas ficam em docs/relatorios/telas/ para o relatório da fase.

import { expect, test, type Page } from './base';

import { abrirCaixa, entrar, gravarPendente, lojaPropria, NOMES, sair, USUARIOS } from './ajuda';

const TELAS = 'docs/relatorios/telas';
const LARGURAS = [
    { nome: 'computador', width: 1366, height: 820 },
    { nome: 'celular', width: 390, height: 844 },
] as const;
const TEMAS = [
    { nome: 'claro', esquema: 'light' },
    { nome: 'escuro', esquema: 'dark' },
] as const;

type Tema = (typeof TEMAS)[number];
type Largura = (typeof LARGURAS)[number];

/** Põe a página no tema e no tamanho; a captura confere a borda direita e grava a tela. */
async function preparar(page: Page, tema: Tema, largura: Largura) {
    await page.setViewportSize({ width: largura.width, height: largura.height });
    await page.emulateMedia({ colorScheme: tema.esquema });
    return async (tela: string) => {
        // Nada da página passa da borda direita da tela (texto longo não alarga a coluna). O que
        // fica dentro de uma faixa que rola de lado (a fila da cozinha) é alcançado rolando; a
        // faixa em si continua conferida.
        const fora = await page.evaluate(() =>
            [...document.querySelectorAll('main *')]
                .filter((elemento) => elemento.getBoundingClientRect().right > window.innerWidth + 1)
                .filter((elemento) => {
                    for (let pai = elemento.parentElement; pai; pai = pai.parentElement) {
                        if (['auto', 'scroll', 'hidden', 'clip'].includes(getComputedStyle(pai).overflowX))
                            return false;
                    }
                    return true;
                })
                .map((elemento) => elemento.outerHTML.slice(0, 80)),
        );
        expect(fora, tela).toEqual([]);
        await page.screenshot({
            path: `${TELAS}/${tela}-${tema.nome}-${largura.nome}.png`,
            animations: 'disabled',
        });
    };
}

test.describe('aparência', () => {
    // Cada tema e tamanho, e cada parte, é independente: os testes se dividem entre os processos,
    // cada um com o próprio servidor e banco (e2e/base.ts).
    test.describe.configure({ mode: 'parallel' });

    for (const tema of TEMAS) {
        for (const largura of LARGURAS) {
            const onde = `no tema ${tema.nome}, no ${largura.nome}`;

            test(`login, Painel e retaguarda ${onde}`, async ({ page }) => {
                const captura = await preparar(page, tema, largura);
                await page.goto('/login');
                await expect(page.locator('html')).toHaveAttribute('data-tema', tema.nome);
                await expect(page.getByRole('heading', { name: 'Entrar na loja' })).toBeVisible();
                await captura('login');

                await page.goto('/cadastro');
                await expect(page.locator('html')).toHaveAttribute('data-tema', tema.nome);
                await expect(page.getByRole('heading', { name: 'Criar minha loja' })).toBeVisible();
                await captura('cadastro');

                await entrar(page, USUARIOS.proprietarioZe);
                await expect(page.locator('html')).toHaveAttribute('data-tema', tema.nome);
                await expect(page.getByRole('heading', { level: 1, name: 'Painel' })).toBeVisible();
                // Os primeiros passos somem depois da primeira venda (H110 CA2), e outro teste do mesmo
                // processo pode ter vendido antes: a captura só espera o painel terminar de carregar.
                await expect(page.getByText('Carregando os primeiros passos')).toHaveCount(0);
                await expect(page.getByText('Nenhum aviso agora.')).toBeVisible();
                await captura('painel');

                await page.goto('/configuracoes');
                await expect(page.getByRole('heading', { level: 1, name: 'Configurações' })).toBeVisible();
                await captura('configuracoes');

                for (const [endereco, titulo, tela] of [
                    ['/usuarios', 'Pessoas', 'pessoas'],
                    ['/perfis', 'Perfis', 'perfis'],
                    ['/seguranca', 'Segurança', 'seguranca'],
                    ['/lojas/nova', 'Criar outra loja', 'loja-nova'],
                    ['/pix', 'Pix da loja', 'pix'],
                    ['/impressoras', 'Impressoras', 'impressoras'],
                    ['/impressoes', 'Impressões', 'impressoes'],
                    ['/clientes', 'Clientes', 'clientes'],
                    ['/vendas', 'Vendas', 'vendas'],
                ] as const) {
                    await page.goto(endereco);
                    await expect(page.getByRole('heading', { level: 1, name: titulo })).toBeVisible();
                    await expect(page.locator('html')).toHaveAttribute('data-tema', tema.nome);
                    await captura(tela);
                }
            });

            test(`estoque e catálogo ${onde}`, async ({ page }) => {
                const captura = await preparar(page, tema, largura);
                await entrar(page, USUARIOS.proprietarioZe);
                for (const [endereco, titulo, tela] of [
                    ['/insumos', 'Insumos', 'insumos'],
                    ['/fornecedores', 'Fornecedores', 'fornecedores'],
                    ['/compras', 'Compras', 'compras'],
                    ['/inventarios', 'Inventário', 'inventario'],
                    ['/categorias', 'Categorias', 'categorias'],
                    ['/produtos', 'Produtos', 'produtos'],
                ] as const) {
                    await page.goto(endereco);
                    await expect(page.getByRole('heading', { level: 1, name: titulo })).toBeVisible();
                    await expect(page.locator('html')).toHaveAttribute('data-tema', tema.nome);
                    await captura(tela);
                }
            });

            test(`delivery, cardápio digital, mesas, WhatsApp e relatórios ${onde}`, async ({ page }) => {
                const captura = await preparar(page, tema, largura);
                await entrar(page, USUARIOS.proprietarioZe);
                for (const [endereco, titulo, tela] of [
                    ['/cardapio-digital', 'Cardápio digital', 'cardapio-digital'],
                    ['/entrega', 'Entrega', 'entrega'],
                    ['/entregas', 'Entregas', 'entregas'],
                    ['/mesas', 'Mesas', 'mesas'],
                    ['/whatsapp', 'WhatsApp', 'whatsapp'],
                    ['/fluxo-de-caixa', 'Fluxo de caixa', 'fluxo-de-caixa'],
                    ['/relatorios/vendas', 'Vendas por canal', 'relatorio-de-vendas'],
                    ['/relatorios/caixa', 'Fechamentos de caixa', 'relatorio-de-caixa'],
                ] as const) {
                    await page.goto(endereco);
                    await expect(page.getByRole('heading', { level: 1, name: titulo })).toBeVisible();
                    await expect(page.locator('html')).toHaveAttribute('data-tema', tema.nome);
                    await captura(tela);
                }

                // Cardápio público, como o cliente abre no celular.
                await page.goto('/cardapio-digital');
                const publicar = page.getByRole('button', { name: 'Publicar cardápio' });
                if (await publicar.isVisible()) await publicar.click();
                const link = await page.getByRole('link', { name: /\/cardapio\/[^?]*$/ }).textContent();
                await page.goto(new URL(link!).pathname);
                await expect(page.getByRole('heading', { name: 'Lancheria do Zé', level: 1 })).toBeVisible();
                await captura('cardapio-publico');
            });

            test(`produto, PDV, gaveta, cozinha e caixa ${onde}`, async ({ page }) => {
                const captura = await preparar(page, tema, largura);
                await entrar(page, USUARIOS.proprietarioZe);
                await page.goto('/produtos');
                await expect(page.getByRole('heading', { level: 1, name: 'Produtos' })).toBeVisible();
                await page
                    .getByRole('link', { name: /^X-Salada/ })
                    .first()
                    .click();
                await expect(page.getByRole('heading', { level: 1, name: 'X-Salada' })).toBeVisible();
                await captura('produto');

                await page.goto('/pdv');
                await expect(page.getByRole('banner', { name: 'Trilho' })).toBeVisible();
                await captura('pdv');

                if (largura.nome === 'celular') {
                    await page.getByRole('banner', { name: 'Trilho' }).getByRole('button', { name: 'Menu' }).click();
                    await expect(page.getByRole('dialog', { name: 'Lancheiro' })).toBeVisible();
                    await captura('gaveta');
                    await page.keyboard.press('Escape');
                }

                // PDV com pedido e o painel de opções aberto (H31, H32), e a cozinha (H34).
                const produtos = page.getByRole('list', { name: 'Produtos' });
                await produtos.getByRole('button', { name: /^Refrigerante lata/ }).click();
                await produtos.getByRole('button', { name: /^X-Salada/ }).click();
                await expect(page.getByRole('region', { name: 'Montar X-Salada' })).toBeVisible();
                await captura('pdv-pedido');

                await page.goto('/cozinha');
                await expect(page.getByRole('heading', { level: 1, name: 'Cozinha' })).toBeVisible();
                await captura('cozinha');

                await page.goto('/caixa');
                await expect(page.getByRole('heading', { level: 1, name: 'Caixa' })).toBeVisible();
                await captura('caixa');
            });

            test(`PDV recebendo em Pix ${onde}`, async ({ page }) => {
                const captura = await preparar(page, tema, largura);
                // PDV recebendo em Pix (H101): numa loja só deste teste, com a chave cadastrada aqui, para não
                // depender da chave que e2e/pix.spec.ts cadastra na Lancheria do Zé.
                await lojaPropria(page);
                await page.goto('/pix');
                await page.getByLabel('Tipo da chave').selectOption('email');
                await page.getByLabel('Chave Pix').fill('loja@ze.com.br');
                await page.getByLabel('Nome do recebedor').fill('Dona da Loja');
                await page.getByLabel('Cidade').fill('Porto Alegre');
                await page.getByLabel('Sua senha').fill('senha-da-loja');
                await page.getByRole('button', { name: 'Salvar Pix' }).click();
                await expect(page.getByText('Pix da loja salvo.', { exact: true })).toBeVisible();
                await abrirCaixa(page);
                await page.goto('/pdv');
                await page
                    .getByRole('list', { name: 'Produtos' })
                    .getByRole('button', { name: /^Refrigerante lata/ })
                    .click();
                await page.keyboard.press('F4');
                await expect(page.getByRole('img', { name: 'QR Code do Pix de R$ 7,00' })).toBeVisible();
                await captura('pdv-pagamento');
            });
        }
    }
});

const PARES: [string, string][] = [
    ['chapa', 'balcao'],
    ['chapa', 'papel'],
    ['chapa', 'elevada'],
    ['chapa-suave', 'balcao'],
    ['chapa-suave', 'papel'],
    ['chapa-suave', 'elevada'],
    ['ketchup', 'balcao'],
    ['ketchup', 'papel'],
    ['ketchup', 'elevada'],
    ['alface', 'balcao'],
    ['alface', 'papel'],
    ['azulejo', 'papel'],
    ['mostarda-escura', 'balcao'],
    ['mostarda-escura', 'papel'],
    ['sobre-mostarda', 'mostarda'],
    ['sobre-ketchup', 'ketchup'],
    ['trilho-texto', 'trilho'],
    ['papel', 'chapa'],
];

async function contrastes(page: Page) {
    return page.evaluate((pares) => {
        const rgb = (token: string) => {
            const amostra = document.createElement('div');
            amostra.style.color = `var(--color-${token})`;
            document.body.append(amostra);
            const valores = getComputedStyle(amostra)
                .color.match(/[\d.]+/g)!
                .map(Number);
            amostra.remove();
            return valores.slice(0, 3);
        };
        const luminancia = (cor: number[]) => {
            const [r, g, b] = cor.map((canal) => {
                const c = canal / 255;
                return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
            });
            return 0.2126 * r + 0.7152 * g + 0.0722 * b;
        };
        return pares.map(([texto, fundo]) => {
            const [a, b] = [luminancia(rgb(texto)), luminancia(rgb(fundo))].sort((x, y) => y - x);
            return { par: `${texto} sobre ${fundo}`, razao: Math.round(((a + 0.05) / (b + 0.05)) * 100) / 100 };
        });
    }, PARES);
}

test('todo par de texto e fundo tem contraste de pelo menos 4,5:1 nos dois temas', async ({ page }) => {
    for (const tema of TEMAS) {
        await page.emulateMedia({ colorScheme: tema.esquema });
        await page.goto('/login');
        await expect(page.locator('html')).toHaveAttribute('data-tema', tema.nome);
        const fracos = (await contrastes(page)).filter((resultado) => resultado.razao < 4.5);
        expect(fracos, `tema ${tema.nome}`).toEqual([]);
    }
});

test('o tema escolhido fica guardado por pessoa e vale antes de o JavaScript carregar', async ({ page }) => {
    await page.emulateMedia({ colorScheme: 'light' });
    await entrar(page, USUARIOS.vendedorZe);
    await expect(page.locator('html')).toHaveAttribute('data-tema', 'claro');

    const tema = page.getByRole('radiogroup', { name: 'Tema' });
    await expect(tema.getByRole('radio', { name: 'Seguir o sistema' })).toHaveAttribute('aria-checked', 'true');
    await tema.getByRole('radio', { name: 'Escuro' }).click();
    await expect(page.locator('html')).toHaveAttribute('data-tema', 'escuro');
    await expect(tema.getByRole('radio', { name: 'Escuro' })).toHaveAttribute('aria-checked', 'true');

    // Sem o JavaScript do aplicativo, só o script do <head> decide: a página já nasce escura.
    await page.route('**/build/assets/*.js', (rota) => rota.abort());
    await page.reload();
    await expect(page.locator('html')).toHaveAttribute('data-tema', 'escuro');
    await page.unroute('**/build/assets/*.js');
    await page.reload();

    // Outra pessoa no mesmo aparelho segue a própria escolha (aqui, o sistema).
    await sair(page, NOMES.vendedorZe);
    await entrar(page, USUARIOS.proprietarioZe);
    await expect(page.locator('html')).toHaveAttribute('data-tema', 'claro');
    await sair(page, NOMES.proprietarioZe);
    await entrar(page, USUARIOS.vendedorZe);
    await expect(page.locator('html')).toHaveAttribute('data-tema', 'escuro');
});

// Junta, quadro a quadro, as propriedades que alguma animação ou transição está mexendo.
async function gravarMovimento(page: Page) {
    await page.addInitScript(() => {
        const vistas = new Set<string>();
        (window as unknown as { movimento: Set<string> }).movimento = vistas;
        const olhar = () => {
            for (const animacao of document.getAnimations()) {
                for (const quadro of (animacao.effect as KeyframeEffect).getKeyframes()) {
                    for (const propriedade of Object.keys(quadro)) vistas.add(propriedade);
                }
            }
            requestAnimationFrame(olhar);
        };
        requestAnimationFrame(olhar);
    });
}

const movimentoVisto = (page: Page) =>
    page.evaluate(() =>
        [...(window as unknown as { movimento: Set<string> }).movimento].filter(
            (propriedade) => !['offset', 'computedOffset', 'easing', 'composite'].includes(propriedade),
        ),
    );

async function percorrer(page: Page) {
    // A sessão guardada volta à página do primeiro login no processo, que pode ser o PDV: começa no
    // Painel, na retaguarda.
    await page.goto('/');
    await expect(page.getByRole('heading', { level: 1, name: 'Painel' })).toBeVisible();
    // Computador: recolher e abrir o menu, trocar o tema, abrir o menu da pessoa, ir ao PDV.
    const botao = page.getByRole('button', { name: 'Menu', exact: true });
    await botao.click();
    await botao.click();
    await page.getByRole('radiogroup', { name: 'Tema' }).getByRole('radio', { name: 'Escuro' }).click();
    await page.getByRole('button', { name: new RegExp(NOMES.vendedorZe) }).click();
    await expect(page.getByRole('menu')).toBeVisible();
    await page.keyboard.press('Escape');
    const menu = page.getByRole('navigation', { name: 'Menu principal' });
    await menu.getByRole('button', { name: 'Operação' }).click();
    await menu.getByRole('link', { name: 'PDV', exact: true }).click();
    // Operação: a gaveta abre e fecha.
    await page.getByRole('banner', { name: 'Trilho' }).getByRole('button', { name: 'Menu' }).click();
    await expect(page.getByRole('dialog', { name: 'Lancheiro' })).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(page.getByRole('dialog', { name: 'Lancheiro' })).toBeHidden();
}

test.describe('movimento', () => {
    // Estes testes conferem as animações: rodam com elas ligadas (e2e/base.ts).
    test.use({ animacoes: true });

    test('sem preferência de movimento, menu, gaveta e menus suspensos se deslocam', async ({ page }) => {
        await gravarMovimento(page);
        await entrar(page, USUARIOS.vendedorZe);
        await percorrer(page);

        const vistas = await movimentoVisto(page);
        expect(vistas).toContain('transform');
        expect(vistas).toContain('width');
    });

    test('com menos movimento, nada se desloca, escala ou muda de largura: só esmaece ou troca de cor', async ({
        page,
    }) => {
        await page.emulateMedia({ reducedMotion: 'reduce' });
        await gravarMovimento(page);
        await entrar(page, USUARIOS.vendedorZe);
        await percorrer(page);

        const vistas = await movimentoVisto(page);
        expect(vistas).toContain('opacity');
        expect(vistas.filter((propriedade) => !/^opacity$|color$|^fill$|^stroke$/i.test(propriedade))).toEqual([]);
    });
});

test('sair com venda a sincronizar pede confirmação, com o foco no botão seguro', async ({ page, context }) => {
    await entrar(page, USUARIOS.vendedorZe);
    await page.goto('/');
    await context.setOffline(true);
    await gravarPendente(page);
    await expect(page.getByText('1 venda a sincronizar', { exact: true })).toBeVisible();

    await page.getByRole('button', { name: new RegExp(NOMES.vendedorZe) }).click();
    await page.getByRole('menuitem', { name: 'Sair' }).click();
    const dialogo = page.getByRole('alertdialog', { name: 'Sair com vendas a sincronizar?' });
    await expect(dialogo).toContainText('Ainda há 1 venda a sincronizar neste aparelho.');
    await expect(dialogo.getByRole('button', { name: 'Continuar conectado' })).toBeFocused();
    await dialogo.getByRole('button', { name: 'Continuar conectado' }).click();
    await expect(dialogo).toBeHidden();
    await expect(page).toHaveURL(/\/$/);

    await page.getByRole('button', { name: new RegExp(NOMES.vendedorZe) }).click();
    await page.getByRole('menuitem', { name: 'Sair' }).click();
    await context.setOffline(false);
    await dialogo.getByRole('button', { name: 'Sair mesmo assim' }).click();
    await expect(page).toHaveURL(/\/login$/);
});

test.describe('Painel sem service worker', () => {
    // A rota abaixo segura a carga adiada dos avisos; com o service worker no controle da página, a
    // requisição passaria por ele e escaparia da rota. Este teste não é sobre o service worker.
    test.use({ serviceWorkers: 'block' });

    test('o Painel mostra esqueleto enquanto carrega os avisos e os primeiros passos com progresso', async ({
        page,
    }) => {
        // Loja nova, com um produto: os primeiros passos somem depois da primeira venda, e outros
        // testes vendem na Lancheria do Zé (C-011).
        await lojaPropria(page);
        // Os avisos só chegam depois de o esqueleto aparecer: espera de condição, sem tempo fixo.
        let soltarAvisos = () => {};
        const esqueletoVisto = new Promise<void>((pronto) => (soltarAvisos = pronto));
        await page.route('**/', async (rota) => {
            if (rota.request().headers()['x-inertia-partial-data']) await esqueletoVisto;
            await rota.continue();
        });
        await page.goto('/');

        await expect(page.getByRole('status', { name: 'Carregando os avisos' })).toBeVisible();
        soltarAvisos();
        await expect(page.getByText('Nenhum aviso agora.')).toBeVisible();
        await expect(page.getByRole('status', { name: 'Carregando os avisos' })).toHaveCount(0);

        const passos = page.getByRole('region', { name: 'Primeiros passos' });
        // O produto da loja nova já cumpre o primeiro passo.
        await expect(passos).toContainText('1 de 4 feitos');
        await expect(passos.getByRole('progressbar', { name: 'Primeiros passos feitos' })).toHaveAttribute(
            'value',
            '1',
        );
        await expect(passos.getByRole('link', { name: 'Abrir o PDV' })).toBeVisible();
        await expect(page.getByRole('term').filter({ hasText: 'Vendas' })).toBeVisible();
        await expect(page.locator('dl')).toContainText('R$ 0,00');
        await expect(page.locator('dl')).toContainText('Fechado');
    });
});

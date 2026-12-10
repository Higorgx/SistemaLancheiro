// Teste de usabilidade (docs/guia-de-usabilidade.md). Não falha por achado: cada achado vira uma linha
// em target/usabilidade.jsonl, e o relatório sai em docs/relatorios/usabilidade.md. Falha só
// quando a tela nem abre.

import { appendFileSync, mkdirSync } from 'node:fs';

import AxeBuilder from '@axe-core/playwright';

import { abrirCaixa, entrar, entrarPelaTela, lojaPropria, SENHA, USUARIOS } from './ajuda';
import type { Locator } from '@playwright/test';

import { expect, test, type Page } from './base';

// Fora de test-results: o Playwright apaga essa pasta a cada rodada.
const SAIDA = 'target/usabilidade.jsonl';
mkdirSync('target', { recursive: true });

type Variante = { tema: 'claro' | 'escuro'; largura: 'computador' | 'celular' };
type Achado = { regra: string; tela: string; variante: string; detalhe: string; alvo?: string };

function anotar(achados: Achado[]) {
    for (const achado of achados) appendFileSync(SAIDA, `${JSON.stringify(achado)}\n`);
}

const TAMANHOS = { computador: { width: 1366, height: 820 }, celular: { width: 390, height: 844 } };
const VARIANTES: Variante[] = [
    { tema: 'claro', largura: 'computador' },
    { tema: 'escuro', largura: 'computador' },
    { tema: 'claro', largura: 'celular' },
    { tema: 'escuro', largura: 'celular' },
];

const RETAGUARDA = [
    '/',
    '/configuracoes',
    '/usuarios',
    '/perfis',
    '/seguranca',
    '/lojas/nova',
    '/pix',
    '/impressoras',
    '/impressoes',
    '/clientes',
    '/vendas',
    '/insumos',
    '/fornecedores',
    '/compras',
    '/inventarios',
    '/categorias',
    '/produtos',
    '/cardapio-digital',
    '/entrega',
    '/entregas',
    '/mesas',
    '/whatsapp',
    '/fluxo-de-caixa',
    '/relatorios/vendas',
    '/relatorios/caixa',
    '/relatorios/entregadores',
    '/relatorios/tendencias',
    '/caixa',
];
const OPERACAO = ['/pdv', '/cozinha'];
const PUBLICAS = ['/login', '/cadastro', '/esqueci-a-senha'];

// Mede o CLS desde o início da página (U-23).
test.use({ animacoes: true });
test.beforeEach(async ({ context }) => {
    await context.addInitScript(() => {
        const janela = window as unknown as { cls: number; saltos: string[] };
        janela.cls = 0;
        janela.saltos = [];
        new PerformanceObserver((lista) => {
            for (const item of lista.getEntries() as unknown as {
                value: number;
                hadRecentInput: boolean;
                sources: { node?: Node }[];
            }[]) {
                if (item.hadRecentInput) continue;
                janela.cls += item.value;
                for (const fonte of item.sources)
                    if (fonte.node instanceof Element) janela.saltos.push(fonte.node.outerHTML.slice(0, 80));
            }
        }).observe({ type: 'layout-shift', buffered: true });
    });
});

async function preparar(page: Page, variante: Variante) {
    await page.setViewportSize(TAMANHOS[variante.largura]);
    await page.emulateMedia({ colorScheme: variante.tema === 'claro' ? 'light' : 'dark', reducedMotion: 'reduce' });
}

/** Abre a tela, mede o tempo até ficar pronta e roda todas as conferências automáticas. */
async function auditar(page: Page, endereco: string, variante: Variante, tela = endereco) {
    const nome = `${variante.largura} ${variante.tema}`;
    const achados: Achado[] = [];
    const anota = (regra: string, detalhe: string, alvo?: string) =>
        achados.push({ regra, tela, variante: nome, detalhe, alvo });

    const erros: string[] = [];
    const aoConsole = (mensagem: { type(): string; text(): string }) => {
        if (mensagem.type() === 'error') erros.push(mensagem.text().slice(0, 160));
    };
    const aoResponder = (resposta: { status(): number; url(): string }) => {
        if (resposta.status() >= 400) erros.push(`${resposta.status()} ${resposta.url()}`);
    };
    page.on('console', aoConsole);
    page.on('response', aoResponder);

    const inicio = Date.now();
    await page.goto(endereco);
    await page.locator('h1, [aria-label="Trilho"]').first().waitFor();
    await expect(page.getByText(/Carregando/)).toHaveCount(0, { timeout: 10_000 });
    const pronta = Date.now() - inicio;
    if (pronta > 2500) anota('U-22', `Pronta em ${pronta} ms`);
    await page.waitForTimeout(500);

    // U-01, U-02, U-03: axe com WCAG 2.2 AA.
    const axe = await new AxeBuilder({ page })
        .withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'])
        .analyze();
    for (const violacao of axe.violations) {
        anota(
            violacao.id === 'color-contrast' ? 'U-02' : violacao.id === 'label' ? 'U-03' : 'U-01',
            `${violacao.id} (${violacao.impact}): ${violacao.help} [${violacao.nodes.length}]`,
            violacao.nodes
                .slice(0, 3)
                .map((no) => no.target.join(' '))
                .join(' | '),
        );
    }

    const celular = variante.largura === 'celular';
    const dom = await page.evaluate((celular) => {
        const lista: { regra: string; detalhe: string; alvo?: string }[] = [];
        const visivel = (elemento: Element) => {
            const caixa = elemento.getBoundingClientRect();
            // checkVisibility também esconde o que está dentro de um <details> fechado.
            return (
                caixa.width > 0 &&
                caixa.height > 0 &&
                elemento.checkVisibility({ contentVisibilityAuto: true, visibilityProperty: true })
            );
        };
        const descrever = (elemento: Element) =>
            (
                elemento.getAttribute('aria-label') ||
                (elemento as HTMLElement).innerText ||
                elemento.getAttribute('name') ||
                elemento.outerHTML
            )
                .trim()
                .replace(/\s+/g, ' ')
                .slice(0, 60);

        // U-04
        const h1 = [...document.querySelectorAll('h1')].filter(visivel);
        if (h1.length !== 1 && !document.querySelector('[aria-label="Trilho"]'))
            lista.push({ regra: 'U-04', detalhe: `${h1.length} h1 visíveis` });
        if (!document.title.trim()) lista.push({ regra: 'U-04', detalhe: 'Página sem <title>' });
        let anterior = 0;
        for (const titulo of document.querySelectorAll('h1, h2, h3, h4, h5, h6')) {
            if (!visivel(titulo)) continue;
            const nivel = Number(titulo.tagName[1]);
            if (anterior && nivel > anterior + 1)
                lista.push({
                    regra: 'U-04',
                    detalhe: `Título pula de h${anterior} para h${nivel}`,
                    alvo: descrever(titulo),
                });
            anterior = nivel;
        }

        // U-07: alvo de toque. Link dentro de frase é exceção do 2.5.8.
        const minimo = celular ? 44 : 24;
        const pequenos = new Map<string, string>();
        for (const alvo of document.querySelectorAll(
            'a[href], button, input:not([type=hidden]), select, textarea, summary, [role=button], [role=tab], [role=radio], [role=checkbox]',
        )) {
            // Link dentro de frase é exceção do 2.5.8; o mapa (Leaflet) é de terceiros.
            if (!visivel(alvo) || alvo.closest('p, .sr-only, .leaflet-container')) continue;
            const caixa = (alvo.closest('label') ?? alvo).getBoundingClientRect();
            if (caixa.width < minimo || caixa.height < minimo) {
                const texto = descrever(alvo);
                pequenos.set(texto, `${Math.round(caixa.width)}×${Math.round(caixa.height)}`);
            }
        }
        for (const [texto, medida] of pequenos)
            lista.push({ regra: 'U-07', detalhe: `Alvo ${medida} px (mínimo ${minimo})`, alvo: texto });

        // U-08
        const viewport = document.querySelector('meta[name=viewport]')?.getAttribute('content') ?? '';
        if (/user-scalable\s*=\s*no|maximum-scale\s*=\s*1(\D|$)/.test(viewport))
            lista.push({ regra: 'U-08', detalhe: `viewport: ${viewport}` });

        // U-11: animação infinita mesmo com movimento reduzido.
        if (matchMedia('(prefers-reduced-motion: reduce)').matches) {
            for (const animacao of document.getAnimations()) {
                if (animacao.effect?.getTiming().iterations === Infinity && animacao.playState === 'running')
                    lista.push({
                        regra: 'U-11',
                        detalhe: 'Animação infinita com movimento reduzido',
                        alvo: descrever((animacao.effect as KeyframeEffect).target as Element),
                    });
            }
        }

        // U-20
        const largura = document.documentElement.clientWidth;
        if (document.scrollingElement!.scrollWidth > largura + 1)
            lista.push({
                regra: 'U-20',
                detalhe: `Página rola de lado (${document.scrollingElement!.scrollWidth} px)`,
                alvo: [...document.querySelectorAll('main *')]
                    .filter((elemento) => elemento.getBoundingClientRect().right > largura + 1)
                    .slice(-3)
                    .map((elemento) => elemento.outerHTML.slice(0, 90))
                    .join(' | '),
            });

        const campos = [...document.querySelectorAll('input, select, textarea')].filter(
            (campo) =>
                visivel(campo) &&
                !['hidden', 'checkbox', 'radio', 'submit', 'button', 'file', 'range', 'color'].includes(
                    (campo as HTMLInputElement).type,
                ),
        ) as HTMLInputElement[];
        for (const campo of campos) {
            const rotulo =
                [...(campo.labels ?? [])].map((label) => label.innerText).join(' ') ||
                campo.getAttribute('aria-label') ||
                (campo.getAttribute('aria-labelledby') ?? '')
                    .split(' ')
                    .map((id) => document.getElementById(id)?.innerText ?? '')
                    .join(' ');
            const nome = `${rotulo} ${campo.name} ${campo.id}`.toLowerCase();
            const quem = (rotulo || campo.placeholder || campo.name).trim().slice(0, 50);

            // U-21
            if (celular && parseFloat(getComputedStyle(campo).fontSize) < 16)
                lista.push({
                    regra: 'U-21',
                    detalhe: `Letra de ${getComputedStyle(campo).fontSize} no campo`,
                    alvo: quem,
                });
            // U-30: rótulo visível (aria-label sozinho não aparece na tela).
            const visto = [...(campo.labels ?? [])].some((label) => visivel(label) && label.innerText.trim());
            // Na tabela, o cabeçalho da coluna é o rótulo visível.
            if (!visto && !campo.getAttribute('aria-labelledby') && !campo.closest('table')?.querySelector('th'))
                lista.push({
                    regra: 'U-30',
                    detalhe: campo.placeholder ? 'Só placeholder, sem rótulo visível' : 'Sem rótulo visível',
                    alvo: quem,
                });
            if (campo.tagName !== 'INPUT') continue;
            // U-31
            const modo = campo.inputMode;
            if (/cep|cpf|cnpj|telefone|celular|whatsapp|fone/.test(nome) && campo.type === 'text' && !modo)
                lista.push({ regra: 'U-31', detalhe: 'Campo numérico sem inputmode ou type tel', alvo: quem });
            if (/e-?mail/.test(nome) && campo.type !== 'email')
                lista.push({ regra: 'U-31', detalhe: `E-mail com type ${campo.type}`, alvo: quem });
            if (
                /pre[cç]o|valor|r\$|troco|taxa/.test(nome) &&
                campo.type === 'text' &&
                !['decimal', 'numeric'].includes(modo)
            )
                lista.push({ regra: 'U-31', detalhe: 'Valor sem inputmode decimal', alvo: quem });
            // U-32
            if (
                /nome|e-?mail|telefone|celular|whatsapp|senha|cep|endere[cç]o|rua|bairro|cidade/.test(nome) &&
                !campo.autocomplete
            )
                lista.push({ regra: 'U-32', detalhe: 'Sem autocomplete', alvo: quem });
        }

        // U-25
        for (const imagem of document.querySelectorAll('img'))
            if (
                visivel(imagem) &&
                !imagem.closest('.leaflet-container') &&
                !(imagem.getAttribute('width') && imagem.getAttribute('height'))
            )
                lista.push({
                    regra: 'U-25',
                    detalhe: 'Imagem sem width e height',
                    alvo: imagem.alt || imagem.src.slice(-40),
                });

        // U-50 a U-53: texto da tela.
        const texto = document.body.innerText;
        for (const termo of texto.match(
            /\b(tenant|payload|sync|null|undefined|NaN|webhook|token|id \d+)\b|\[object Object\]/gi,
        ) ?? [])
            lista.push({ regra: 'U-50', detalhe: `Termo técnico na tela: "${termo}"` });
        for (const valor of texto.match(/R\$\s?\d+\.\d{2}\b|\b\d{4}-\d{2}-\d{2}\b/g) ?? [])
            lista.push({ regra: 'U-51', detalhe: `Formato fora do padrão: "${valor}"` });
        if (/\.\.\./.test(texto)) lista.push({ regra: 'U-52', detalhe: 'Três pontos em vez de "…"' });
        for (const botao of document.querySelectorAll('button, a[href]'))
            if (
                visivel(botao) &&
                /^(ok|enviar|submit|clique aqui|aqui|continuar)$/i.test((botao as HTMLElement).innerText.trim())
            )
                lista.push({ regra: 'U-53', detalhe: 'Botão genérico', alvo: (botao as HTMLElement).innerText.trim() });

        // U-54
        const principais = [...document.querySelectorAll('button, a[href]')].filter(
            (botao) => visivel(botao) && botao.className.toString().split(' ').includes('bg-mostarda'),
        );
        if (principais.length > 1)
            lista.push({
                regra: 'U-54',
                detalhe: `${principais.length} botões principais`,
                alvo: principais.map(descrever).join(' | '),
            });

        const janela = window as unknown as { cls: number; saltos: string[] };
        return { lista, cls: janela.cls, saltos: [...new Set(janela.saltos)].slice(0, 3).join(' | ') };
    }, celular);
    for (const item of dom.lista) anota(item.regra, item.detalhe, item.alvo);
    if (dom.cls >= 0.1) anota('U-23', `CLS ${dom.cls.toFixed(3)}`, dom.saltos);

    // U-55: menu da retaguarda com a tela atual marcada (no computador o menu fica à mostra).
    // Caixa e Vendas usam o trilho da operação, como o PDV (por desenho).
    if (!celular && RETAGUARDA.includes(endereco) && !['/caixa', '/vendas', '/lojas/nova'].includes(endereco)) {
        const menu = page.getByRole('navigation', { name: 'Menu principal' });
        if (!(await menu.isVisible())) anota('U-55', 'Sem o menu principal');
        else if ((await menu.locator('[aria-current="page"]').count()) === 0)
            anota('U-55', 'Menu sem a tela atual marcada');
    }

    // U-05 e U-06: as 15 primeiras paradas do Tab, só numa variante (o foco é igual nas outras).
    if (variante.tema === 'claro' && !celular) {
        await page.locator('body').click({ position: { x: 1, y: 1 } });
        for (let i = 0; i < 15; i++) {
            await page.keyboard.press('Tab');
            const foco = await page.evaluate(() => {
                const elemento = document.activeElement as HTMLElement | null;
                if (!elemento || elemento === document.body) return null;
                const estilo = getComputedStyle(elemento);
                const anel =
                    (estilo.outlineStyle !== 'none' && parseFloat(estilo.outlineWidth) > 0) ||
                    estilo.boxShadow !== 'none';
                const caixa = elemento.getBoundingClientRect();
                const x = Math.min(Math.max(caixa.left + caixa.width / 2, 0), innerWidth - 1);
                const y = Math.min(Math.max(caixa.top + caixa.height / 2, 0), innerHeight - 1);
                const topo = document.elementFromPoint(x, y);
                const coberto =
                    topo !== null && topo !== elemento && !elemento.contains(topo) && !topo.contains(elemento);
                const nome = (elemento.getAttribute('aria-label') || elemento.innerText || elemento.tagName)
                    .trim()
                    .slice(0, 50);
                return { anel, coberto, nome, cobertoPor: topo?.outerHTML.slice(0, 60) };
            });
            if (!foco) break;
            if (!foco.anel) anota('U-05', 'Foco sem anel visível', foco.nome);
            if (foco.coberto) anota('U-06', `Foco coberto por ${foco.cobertoPor}`, foco.nome);
        }
    }

    // U-24: erros da tela (ignora o 401/419 esperado de quem não entrou).
    page.off('console', aoConsole);
    page.off('response', aoResponder);
    for (const erro of new Set(erros)) anota('U-24', erro);

    anotar(achados);
    return achados;
}

test.describe('telas', () => {
    test.describe.configure({ mode: 'parallel' });

    for (const variante of VARIANTES) {
        const onde = `${variante.largura} ${variante.tema}`;

        test(`públicas, ${onde}`, async ({ page }) => {
            await preparar(page, variante);
            for (const endereco of PUBLICAS) await auditar(page, endereco, variante);
        });

        test(`retaguarda, ${onde}`, async ({ page }) => {
            test.setTimeout(300_000);
            await preparar(page, variante);
            await entrar(page, USUARIOS.proprietarioZe);
            for (const endereco of RETAGUARDA) await auditar(page, endereco, variante);
        });

        test(`operação e cardápio público, ${onde}`, async ({ page }) => {
            test.setTimeout(120_000);
            await preparar(page, variante);
            await entrar(page, USUARIOS.proprietarioZe);
            for (const endereco of OPERACAO) await auditar(page, endereco, variante);
            await page.goto('/cardapio-digital');
            const publicar = page.getByRole('button', { name: 'Publicar cardápio' });
            if (await publicar.isVisible()) await publicar.click();
            const link = new URL((await page.getByRole('link', { name: /\/cardapio\/[^?]*$/ }).textContent())!)
                .pathname;
            await auditar(page, link, variante, '/cardapio/{loja}');
        });
    }
});

/** Espera o elemento aparecer; o isVisible do Playwright não espera. */
const aparece = (alvo: Locator, ms: number) =>
    alvo
        .waitFor({ state: 'visible', timeout: ms })
        .then(() => true)
        .catch(() => false);

/** Captura de prova de um achado de tarefa; devolve o caminho. */
async function foto(page: Page, nome: string) {
    const caminho = `target/usabilidade/${nome}.png`;
    await page.screenshot({ path: caminho });
    return caminho;
}

test.describe('tarefas', () => {
    const variante = 'tarefa';
    const anota = (tela: string, regra: string, detalhe: string, alvo?: string) =>
        anotar([{ regra, tela, variante, detalhe, alvo }]);

    test('entrar: senha errada, colar senha e Enter', async ({ page }) => {
        await page.goto('/login');
        const email = page.getByLabel('E-mail');
        const senha = page.getByLabel('Senha', { exact: true });

        // U-10: colar não é bloqueado.
        const bloqueado = await senha.evaluate((campo) => {
            const evento = new ClipboardEvent('paste', { cancelable: true, bubbles: true });
            return !campo.dispatchEvent(evento);
        });
        if (bloqueado) anota('/login', 'U-10', 'Colar na senha é bloqueado');

        await email.fill(USUARIOS.proprietarioZe);
        await senha.fill('errada-de-proposito');
        await senha.press('Enter');
        const erro = page.locator('[role=alert], p.text-ketchup').first();
        if (!(await aparece(erro, 5000)))
            anota('/login', 'U-34', 'Senha errada sem mensagem visível', await foto(page, 'login-senha-errada'));
        else anota('/login', 'info', `Erro mostrado: "${(await erro.innerText()).trim()}"`);
        if ((await email.inputValue()) !== USUARIOS.proprietarioZe)
            anota('/login', 'U-34', 'O e-mail digitado sumiu depois do erro');

        await senha.fill(SENHA);
        await senha.press('Enter');
        await expect(page).not.toHaveURL(/\/login$/);
    });

    test('cadastro de produto: vazio, erro, foco e confirmação', async ({ page }) => {
        await lojaPropria(page);
        await page.goto('/produtos');
        const formulario = page.getByRole('region', { name: 'Novo produto' });
        await formulario.getByRole('button', { name: 'Criar produto' }).click();
        await page.waitForTimeout(800);

        const focado = await page.evaluate(() => {
            const campo = document.activeElement as HTMLInputElement | null;
            return {
                invalido: campo?.getAttribute('aria-invalid') === 'true' || (campo?.matches?.(':invalid') ?? false),
                nome: campo?.labels?.[0]?.innerText ?? campo?.tagName ?? '',
            };
        });
        const erros = await formulario.locator('[aria-invalid="true"]').count();
        const nativo = await formulario.locator('input:invalid').count();
        if (erros === 0 && nativo === 0) anota('/produtos', 'U-33', 'Enviar vazio não marca nenhum campo');
        else if (!focado.invalido)
            anota('/produtos', 'U-33', 'O foco não vai para o primeiro campo com erro', focado.nome);
        else anota('/produtos', 'info', `Enviar vazio: ${erros || nativo} campo(s) com erro, foco em "${focado.nome}"`);

        await formulario.getByLabel('Nome').fill('Pastel de queijo');
        await formulario.getByLabel('Preço (R$)').fill('9,50');
        const categoria = formulario.getByLabel('Categoria');
        if ((await categoria.inputValue()) === '') await categoria.selectOption({ index: 1 });
        await formulario.getByRole('button', { name: 'Criar produto' }).click();
        const aviso = page.getByText(/^Produto .+ (criado|salvo)\.$/);
        if (!(await aparece(aviso.first(), 5000)))
            anota(
                '/produtos',
                'U-40',
                'Criar produto sem aviso de confirmação com o mesmo verbo',
                await foto(page, 'produto-criado'),
            );
        else anota('/produtos', 'info', `Confirmação: "${(await aviso.first().innerText()).trim()}"`);
    });

    test('excluir categoria pede confirmação com o foco no botão seguro', async ({ page }) => {
        await lojaPropria(page);
        await page.goto('/categorias');
        await page.getByRole('button', { name: 'Excluir' }).first().click();
        const dialogo = page.getByRole('alertdialog').or(page.getByRole('dialog'));
        if (!(await aparece(dialogo, 3000))) {
            anota('/categorias', 'U-41', 'Excluir sem confirmação');
            return;
        }
        const foco = await page.evaluate(() => (document.activeElement as HTMLElement).innerText.trim());
        if (/excluir/i.test(foco)) anota('/categorias', 'U-41', 'O foco começa no botão destrutivo', foco);
        else anota('/categorias', 'info', `Confirmação com foco em "${foco}"`);
        await page.keyboard.press('Escape');
        if (
            !(await dialogo
                .waitFor({ state: 'hidden', timeout: 2000 })
                .then(() => true)
                .catch(() => false))
        )
            anota('/categorias', 'U-44', 'Esc não fecha o diálogo');
        await expect(dialogo).toBeHidden();
        const devolvido = await page.evaluate(() => (document.activeElement as HTMLElement).innerText.trim());
        if (devolvido !== 'Excluir')
            anota('/categorias', 'U-44', 'O foco não volta para quem abriu o diálogo', devolvido);
    });

    test('gaveta do celular fecha com Esc e devolve o foco', async ({ page }) => {
        await page.setViewportSize(TAMANHOS.celular);
        await entrar(page, USUARIOS.vendedorZe);
        await page.goto('/');
        const menu = page.getByRole('button', { name: 'Menu' }).first();
        await menu.click();
        const gaveta = page.getByRole('dialog');
        await expect(gaveta).toBeVisible();
        await page.keyboard.press('Escape');
        await gaveta.waitFor({ state: 'hidden', timeout: 2000 }).catch(() => {});
        if (await gaveta.isVisible()) anota('/', 'U-44', 'Esc não fecha a gaveta');
        else if (!(await menu.evaluate((botao) => botao === document.activeElement)))
            anota('/', 'U-44', 'O foco não volta ao botão Menu');
    });

    test('vender um item no PDV: toques e teclado', async ({ page }) => {
        await lojaPropria(page);
        await abrirCaixa(page);
        await page.goto('/pdv');
        let toques = 0;
        await page
            .getByRole('list', { name: 'Produtos' })
            .getByRole('button', { name: /^Refrigerante lata/ })
            .click();
        toques++;
        const receber = page.getByRole('button', { name: /^F9 Receber/ });
        await receber.click();
        toques++;
        // Pagamento já vem em dinheiro: o segundo F9 recebe.
        await receber.click();
        toques++;
        const feito = await aparece(page.getByText(/^Pedido [0-9A-F]{4}-\d{4} recebido\.$/).first(), 5000);
        if (!feito)
            anota(
                '/pdv',
                'U-60',
                `Venda sem confirmação visível depois de ${toques} toques`,
                await foto(page, 'pdv-venda'),
            );
        else if (toques > 3) anota('/pdv', 'U-60', `Venda em ${toques} toques (meta: 3)`);
        else anota('/pdv', 'info', `Venda em ${toques} toques`);

        // U-61: atalhos escritos nos botões principais.
        const atalhos = await page.getByRole('button', { name: /^F\d+ / }).count();
        if (atalhos === 0) anota('/pdv', 'U-61', 'Nenhum botão com atalho escrito');
        else anota('/pdv', 'info', `${atalhos} botões com atalho de teclado escrito`);
    });

    test('cliente pede pelo cardápio público sem criar conta', async ({ page, browser }) => {
        await entrarPelaTela(page, USUARIOS.proprietarioZe);
        await page.goto('/cardapio-digital');
        const publicar = page.getByRole('button', { name: 'Publicar cardápio' });
        if (await publicar.isVisible()) await publicar.click();
        const link = new URL((await page.getByRole('link', { name: /\/cardapio\/[^?]*$/ }).textContent())!).pathname;

        const cliente = await browser.newPage({ viewport: TAMANHOS.celular, baseURL: new URL(page.url()).origin });
        await cliente.goto(link);
        let toques = 0;
        await cliente.getByRole('button', { name: 'Adicionar Refrigerante lata' }).click();
        toques++;
        await cliente.getByRole('button', { name: 'Ver pedido' }).click();
        toques++;
        // A conta é opcional (D-124): sem entrar, o botão de confirmar precisa estar ali.
        if (!(await aparece(cliente.getByRole('button', { name: /^Confirmar pedido/ }), 3000)))
            anota('/cardapio/{loja}', 'U-62', 'Sem confirmar pedido para quem não entrou na conta');
        const campos = await cliente.locator('input:visible, select:visible, textarea:visible').count();
        anota('/cardapio/{loja}', 'info', `Até o resumo do pedido: ${toques} toques e ${campos} campos para preencher`);
        await cliente.close();
    });
});

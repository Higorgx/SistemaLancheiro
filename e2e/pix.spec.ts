// H100: o Proprietário cadastra a chave Pix da loja com a senha de novo (RF-10 CA5, RN-16).
// H101: QR Code e copia e cola do Pix montados no aparelho (RF-10 CA6, CA7, CA11, CA12).

import { readFileSync } from 'node:fs';

import { expect, test, type Page } from '@playwright/test';

import { brCode, decodificar, type Cobranca } from '../resources/js/pix';
import { abrirCaixa, entrar, SENHA, USUARIOS } from './ajuda';

interface Vetor {
    entrada: Cobranca;
    codigo: string;
    campos: Record<string, string>;
}

const VETORES: Vetor[] = JSON.parse(readFileSync('tests/fixtures/pix.json', 'utf8'));

test('o proprietário cadastra a chave Pix com a senha de novo', async ({ page }) => {
    // Loja própria do teste, para não mexer no Pix das lojas de demonstração.
    await page.goto('/cadastro');
    await page.getByLabel('Seu nome').fill('Paula Ribeiro');
    await page.getByLabel('E-mail').fill(`dona-${Date.now()}@pix.test`);
    await page.getByLabel('Senha').fill('senha-da-loja');
    await page.getByLabel('Nome da loja').fill('Lanches da Paula');
    await page.getByRole('radio', { name: /Balcão \+ mesas/ }).check();
    await page.getByRole('button', { name: 'Criar loja' }).click();
    await expect(page).toHaveURL(/\/$/);

    await page.getByRole('navigation', { name: 'Menu principal' }).getByRole('link', { name: 'Pix' }).click();
    await expect(page.getByRole('heading', { level: 1, name: 'Pix da loja' })).toBeVisible();
    await expect(page.getByRole('radio', { name: /Pix pela chave/ })).toBeChecked();

    await page.getByLabel('Tipo da chave').selectOption('cpf');
    await page.getByLabel('Chave Pix').fill('529.982.247-24');
    await page.getByLabel('Nome do recebedor').fill('Paula Ribeiro');
    await page.getByLabel('Cidade').fill('Porto Alegre');
    await page.getByLabel('Sua senha').fill('senha-da-loja');
    await page.getByRole('button', { name: 'Salvar Pix' }).click();
    await expect(page.getByText('CPF inválido: confira os 11 números.')).toBeVisible();
    await expect(page.getByLabel('Chave Pix')).toBeFocused();

    await page.getByLabel('Chave Pix').fill('529.982.247-25');
    await page.getByLabel('Sua senha').fill('senha-errada');
    await page.getByRole('button', { name: 'Salvar Pix' }).click();
    await expect(page.getByText('Senha não confere.')).toBeVisible();

    await page.getByLabel('Sua senha').fill('senha-da-loja');
    await page.getByRole('button', { name: 'Salvar Pix' }).click();
    await expect(page.getByText('Pix da loja salvo.', { exact: true })).toBeVisible();
    await page.reload();
    await expect(page.getByLabel('Chave Pix')).toHaveValue('52998224725');
    await expect(page.getByLabel('Sua senha')).toHaveValue('');
});

test('H101: os vetores do Pix dão o mesmo código no TypeScript e no Rust', () => {
    expect(VETORES.length).toBeGreaterThanOrEqual(3);
    for (const vetor of VETORES) {
        expect(brCode(vetor.entrada)).toBe(vetor.codigo);
        expect(decodificar(vetor.codigo)).toEqual(vetor.campos);
    }
    expect(() => decodificar(VETORES[0].codigo.replace('43.00', '34.00'))).toThrow('CRC não confere.');
});

/** Lê o QR Code como ele aparece na tela: captura da imagem e leitura com o jsQR dentro do navegador. */
async function lerQrDaTela(page: Page): Promise<string | null> {
    const qr = page.getByRole('img', { name: /^QR Code do Pix/ });
    const imagem = (await qr.screenshot()).toString('base64');
    await page.addScriptTag({ path: 'node_modules/jsqr/dist/jsQR.js' });
    return page.evaluate(async (png) => {
        const figura = new Image();
        figura.src = `data:image/png;base64,${png}`;
        await figura.decode();
        const tela = document.createElement('canvas');
        tela.width = figura.width;
        tela.height = figura.height;
        const contexto = tela.getContext('2d')!;
        contexto.drawImage(figura, 0, 0);
        const pixels = contexto.getImageData(0, 0, tela.width, tela.height);
        const leitor = (window as unknown as { jsQR: (d: Uint8ClampedArray, w: number, h: number) => { data: string } | null })
            .jsQR;
        return leitor(pixels.data, pixels.width, pixels.height)?.data ?? null;
    }, imagem);
}

test('H101: Pix sem chave fica desativado; com chave, o QR Code aparece sem internet e lê o código do Rust', async ({
    browser,
}) => {
    // No PDV, o UUID da venda é o do vetor, para o código ser o mesmo que o Rust conferiu. O teste
    // não conclui a venda, então nenhum evento é gravado com esse UUID.
    const vetor = VETORES.find((outro) => outro.entrada.valor_centavos === 700 && outro.entrada.chave === 'loja@ze.com.br')!;
    const caixa = await browser.newContext();
    await caixa.addInitScript((uuid) => {
        const original = crypto.randomUUID.bind(crypto);
        crypto.randomUUID = () =>
            location.pathname === '/pdv' ? (uuid as ReturnType<Crypto['randomUUID']>) : original();
    }, vetor.entrada.venda);
    const page = await caixa.newPage();
    await entrar(page, USUARIOS.vendedorZe);
    await abrirCaixa(page);
    await page.goto('/pdv');
    const produtos = page.getByRole('list', { name: 'Produtos' });
    await produtos.getByRole('button', { name: /^Refrigerante lata/ }).click();
    const botaoPix = page.getByRole('button', { name: 'F4 Pix' });
    await expect(botaoPix).toBeDisabled();
    await expect(page.getByText('Pix: a loja ainda não cadastrou a chave.')).toBeVisible();
    await expect(page.getByRole('link', { name: 'Cadastrar chave Pix' })).toHaveCount(0);

    // O proprietário vê o atalho para cadastrar a chave.
    const dono = await (await browser.newContext()).newPage();
    await entrar(dono, USUARIOS.proprietarioZe);
    await dono.goto('/pdv');
    await dono.getByRole('link', { name: 'Cadastrar chave Pix' }).click();
    await expect(dono.getByRole('heading', { level: 1, name: 'Pix da loja' })).toBeVisible();
    await dono.getByLabel('Tipo da chave').selectOption('email');
    await dono.getByLabel('Chave Pix').fill(vetor.entrada.chave);
    await dono.getByLabel('Nome do recebedor').fill(vetor.entrada.recebedor);
    await dono.getByLabel('Cidade').fill(vetor.entrada.cidade);
    await dono.getByLabel('Sua senha').fill(SENHA);
    await dono.getByRole('button', { name: 'Salvar Pix' }).click();
    await expect(dono.getByText('Pix da loja salvo.', { exact: true })).toBeVisible();

    // Sem internet, o caixa monta o QR Code no aparelho.
    await page.reload();
    await produtos.getByRole('button', { name: /^Refrigerante lata/ }).click();
    await caixa.setOffline(true);
    await expect(botaoPix).toBeEnabled();
    await page.keyboard.press('F4');
    const pagamento = page.getByRole('region', { name: 'Pagamento' });
    await expect(pagamento.getByRole('img', { name: 'QR Code do Pix de R$ 7,00' })).toBeVisible();
    await expect(pagamento.getByText('Lancheria do Zé')).toBeVisible();
    await expect(pagamento.getByLabel('Pix copia e cola')).toHaveValue(vetor.codigo);
    await expect(pagamento.getByRole('button', { name: 'Imprimir QR Code' })).toBeDisabled();
    expect(await lerQrDaTela(page)).toBe(vetor.codigo);

    // Com internet, o QR Code vai para a fila de impressão.
    await caixa.setOffline(false);
    await pagamento.getByRole('button', { name: 'Imprimir QR Code' }).click();
    await expect(page.getByText('QR Code do Pix enviado para a impressora.')).toBeVisible();
});

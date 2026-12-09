// H42 (parcial, C-010): o cupom fiscal, que ainda não é gerado, aparece desativado, com a etapa em
// que chega; os que já saem, inclusive retirada e pré-conta, ligam e desligam.

import { expect, test } from './base';

import { lojaPropria } from './ajuda';

test('documentos ainda não gerados aparecem desativados com a etapa em que chegam', async ({ page }) => {
    await lojaPropria(page);
    await page.goto('/impressoras');
    const documentos = page.getByRole('form', { name: 'Documentos impressos' });

    for (const [nome, quando] of [['Cupom fiscal', 'Chega na Fase 13, com a nota fiscal (NFC-e).']]) {
        const opcao = documentos.getByRole('checkbox', { name: nome, exact: true });
        await expect(opcao).toBeDisabled();
        await expect(opcao).not.toBeChecked();
        await expect(opcao).toHaveAccessibleDescription(quando);
    }

    for (const nome of [
        'Comprovante de pagamento',
        'Fechamento do caixa',
        'Sangria',
        'Suprimento',
        'Ficha',
        'Retirada',
        'Pré-conta',
    ]) {
        await expect(documentos.getByRole('checkbox', { name: nome, exact: true })).toBeEnabled();
    }
    await documentos.getByRole('checkbox', { name: 'Ficha', exact: true }).check();
    await documentos.getByRole('button', { name: 'Salvar documentos' }).click();
    await expect(page.getByText('Documentos salvos.', { exact: true })).toBeVisible();
    await page.reload();
    await expect(documentos.getByRole('checkbox', { name: 'Ficha', exact: true })).toBeChecked();
});

test('teste Bluetooth conecta pela serial e manda o ESC/POS com a página de código', async ({ page }) => {
    // Impressora serial simulada: guarda o que o navegador escreve.
    await page.addInitScript(() => {
        const enviados: number[][] = [];
        Object.assign(window, { enviados });
        Object.defineProperty(navigator, 'serial', {
            value: {
                requestPort: async () => ({
                    open: async () => undefined,
                    close: async () => undefined,
                    getInfo: () => ({}),
                    writable: new WritableStream<Uint8Array>({ write: (pedaco) => void enviados.push([...pedaco]) }),
                }),
            },
        });
    });
    await lojaPropria(page);
    await page.goto('/impressoras/teste-bluetooth');
    await expect(page.getByRole('listitem').filter({ hasText: 'Web Serial' })).toContainText('Disponível');
    await page.getByRole('button', { name: 'Conectar por Bluetooth (serial)' }).click();
    await expect(page.getByText(/^Conectado:/)).toBeVisible();

    await page.getByRole('button', { name: 'Só CP850' }).click();
    await expect(page.getByText('Enviado. Confira o papel.')).toBeVisible();
    const bytes = await page.evaluate(() => (window as unknown as { enviados: number[][] }).enviados.flat());
    // ESC @, ESC t 2 (PC850), "Ação" com ç = 0x87 e ã = 0xc6, e o corte no fim.
    expect(bytes.slice(0, 5)).toEqual([0x1b, 0x40, 0x1b, 0x74, 2]);
    const acao = [0x41, 0x87, 0xc6, 0x6f];
    expect(bytes.some((_, i) => acao.every((byte, j) => bytes[i + j] === byte))).toBe(true);
    expect(bytes.slice(-4)).toEqual([0x1d, 0x56, 0x42, 0x03]);
});

test.describe('no iPhone', () => {
    test.use({
        userAgent:
            'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) CriOS/131.0 Mobile/15E148 Safari/604.1',
        viewport: { width: 390, height: 844 },
    });

    test('impressora Bluetooth: a página avisa que não funciona e aponta o agente', async ({ page }) => {
        await lojaPropria(page);
        await page.goto('/impressoras/teste-bluetooth');
        await expect(
            page.getByText(/No iPhone e no iPad a impressão Bluetooth pelo navegador não funciona/),
        ).toBeVisible();
        await expect(page.getByText(/agente de impressão no computador do caixa/)).toBeVisible();
    });
});

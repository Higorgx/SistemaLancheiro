// H42 (parcial, C-010): documento que ainda não é gerado aparece desativado, com a etapa em que chega;
// os que já saem ligam e desligam.

import { expect, test } from '@playwright/test';

import { lojaPropria } from './ajuda';

test('documentos ainda não gerados aparecem desativados com a etapa em que chegam', async ({ page }) => {
    await lojaPropria(page);
    await page.goto('/impressoras');
    const documentos = page.getByRole('form', { name: 'Documentos impressos' });

    for (const [nome, quando] of [
        ['Cupom fiscal', 'Chega na Fase 13, com a nota fiscal (NFC-e).'],
        ['Retirada', 'Chega na Fase 10, com o pedido para retirada.'],
        ['Pré-conta', 'Chega na Fase 11, com o atendimento em mesa.'],
    ]) {
        const opcao = documentos.getByRole('checkbox', { name: nome, exact: true });
        await expect(opcao).toBeDisabled();
        await expect(opcao).not.toBeChecked();
        await expect(opcao).toHaveAccessibleDescription(quando);
    }

    for (const nome of ['Comprovante de pagamento', 'Fechamento do caixa', 'Sangria', 'Suprimento', 'Ficha']) {
        await expect(documentos.getByRole('checkbox', { name: nome, exact: true })).toBeEnabled();
    }
    await documentos.getByRole('checkbox', { name: 'Ficha', exact: true }).check();
    await documentos.getByRole('button', { name: 'Salvar documentos' }).click();
    await expect(page.getByText('Documentos salvos.', { exact: true })).toBeVisible();
    await page.reload();
    await expect(documentos.getByRole('checkbox', { name: 'Ficha', exact: true })).toBeChecked();
    await documentos.screenshot({ path: 'docs/relatorios/telas/documentos-impressos-claro-computador.png' });
});

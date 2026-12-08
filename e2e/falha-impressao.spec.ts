// H45: falha de impressão aparece no PDV com "Tentar de novo" (RF-06 CA4, RF-18 CA4, RN-09).
// O agente de verdade é pareado pela tela Impressoras (H44) e informa a falha pela rota dele.

import { expect, test } from '@playwright/test';

import { abrirCaixa, lojaPropria, receberEmDinheiro } from './ajuda';

interface Documento {
    id: string;
    tipo: string;
    conteudo: string;
}

test('a falha de impressão avisa no PDV e volta para a fila com "Tentar de novo"', async ({ page }) => {
    // Loja própria: o agente pareado aqui não muda o Painel de outros testes (C-011).
    await lojaPropria(page);

    // Pareia um agente pela tela, como a dona faria.
    await page.goto('/impressoras');
    const nome = `Caixa e2e ${Date.now()}`;
    await page.getByLabel('Nome do computador').fill(nome);
    await page.getByRole('button', { name: 'Gerar código de pareamento' }).click();
    const codigo = (await page
        .getByRole('status')
        .filter({ hasText: 'Código de pareamento' })
        .locator('code')
        .textContent())!;
    const pareamento = await page.request.post('/agente/pareamento', {
        data: { codigo },
        headers: { accept: 'application/json' },
    });
    expect(pareamento.status()).toBe(201);
    const { token } = (await pareamento.json()) as { token: string };
    const agente = { authorization: `Bearer ${token}` };

    // Uma venda gera a comanda da cozinha.
    await abrirCaixa(page);
    await page.goto('/pdv');
    await page
        .getByRole('region', { name: 'Produtos' })
        .getByRole('button', { name: /^Refrigerante lata/ })
        .click();
    await receberEmDinheiro(page);

    let comanda: Documento | undefined;
    await expect
        .poll(
            async () => {
                const fila = (await (
                    await page.request.get('/agente/documentos', { headers: agente })
                ).json()) as Documento[];
                comanda = fila.find((documento) => documento.tipo === 'comanda_cozinha');
                return comanda !== undefined;
            },
            { timeout: 15_000 },
        )
        .toBe(true);
    const titulo = comanda!.conteudo.split('\n')[0];
    const resultado = await page.request.post(`/agente/documentos/${comanda!.id}/resultado`, {
        data: { resultado: 'falha', motivo: 'Impressora sem papel' },
        headers: { ...agente, accept: 'application/json' },
    });
    expect(resultado.status()).toBe(204);

    await page.goto('/pdv');
    const aviso = page.getByRole('alert').filter({ hasText: 'não imprim' });
    await expect(aviso).toBeVisible();
    await expect(aviso.getByText(titulo, { exact: true })).toBeVisible();
    await expect(aviso.getByText(/Impressora sem papel/)).toBeVisible();

    await aviso.getByRole('button', { name: `Tentar de novo: ${titulo}` }).click();
    await expect(page.getByText(titulo, { exact: true })).toHaveCount(0);

    // Volta a pendente: o agente a recebe de novo e imprime.
    const fila = (await (await page.request.get('/agente/documentos', { headers: agente })).json()) as Documento[];
    expect(fila.some((documento) => documento.id === comanda!.id)).toBe(true);
    const impresso = await page.request.post(`/agente/documentos/${comanda!.id}/resultado`, {
        data: { resultado: 'impresso' },
        headers: { ...agente, accept: 'application/json' },
    });
    expect(impresso.status()).toBe(204);

    // Desligado pela tela, o agente perde o acesso (H44 CA2).
    await page.goto('/impressoras');
    await page.getByRole('button', { name: `Revogar ${nome}` }).click();
    await page.getByRole('alertdialog').getByRole('button', { name: 'Revogar agente' }).click();
    // Com a confirmação aberta o resto da página fica oculto; o aviso marca a volta do servidor.
    await expect(
        page.getByText('Agente revogado. Para voltar a imprimir, gere um novo código.', { exact: true }),
    ).toBeVisible();
    await expect(page.getByRole('button', { name: `Revogar ${nome}` })).toHaveCount(0);
    expect((await page.request.get('/agente/documentos', { headers: agente })).status()).toBe(401);
});

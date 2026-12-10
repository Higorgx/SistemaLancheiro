// H69: no PDV, a entrega pede cliente e endereço antes de receber; retirada não pede. C-014: a taxa
// da regra da loja soma ao que se recebe. Loja própria (C-011).

import { expect, test } from './base';

import { abrirCaixa, lojaPropria, receberEmDinheiro } from './ajuda';

test('H69, C-014, H108, H113 e H142: entrega no PDV pede cliente e endereço e cobra a taxa; retirada não pede; link e acerto do entregador', async ({
    page,
}) => {
    await lojaPropria(page);
    await page.goto('/clientes');
    const novo = page.getByRole('region', { name: 'Novo cliente' });
    await novo.getByLabel('Nome').fill('Elisa Rocha');
    await novo.getByLabel('Telefone').fill('(51) 98765-4321');
    await novo.getByRole('button', { name: 'Cadastrar cliente' }).click();
    await page.getByRole('region', { name: 'Clientes da loja' }).getByRole('link', { name: 'Elisa Rocha' }).click();
    const endereco = page.getByRole('region', { name: 'Novo endereço' });
    await endereco.getByLabel('Rua ou avenida').fill('Rua das Flores');
    await endereco.getByLabel('Número').fill('120');
    await endereco.getByLabel('Bairro').fill('Centro');
    await endereco.getByLabel('Cidade').fill('Porto Alegre');
    await endereco.getByRole('button', { name: 'Adicionar endereço' }).click();
    await expect(page.getByText(/Rua das Flores/)).toBeVisible();

    await page.goto('/entrega');
    await page.getByLabel('Taxa fixa', { exact: true }).check();
    await page.getByLabel('Taxa fixa (R$)').fill('5,00');
    await page.getByRole('button', { name: 'Salvar entrega' }).click();
    await expect(page.getByText('Entrega salva.', { exact: true })).toBeVisible();
    await page.getByLabel('Nome do entregador').fill('Carlos Moto');
    await page.getByLabel('Telefone', { exact: true }).fill('(51) 99999-0000');
    await page.getByRole('button', { name: 'Incluir entregador' }).click();
    await expect(page.getByRole('button', { name: 'Desativar Carlos Moto' })).toBeVisible();

    await abrirCaixa(page);
    await page.goto('/pdv');
    const refri = page.getByRole('list', { name: 'Produtos' }).getByRole('button', { name: /^Refrigerante lata/ });
    const receber = page.getByRole('button', { name: /^F9 Receber/ });

    // Entrega: sem cliente e sem endereço não recebe.
    await refri.click();
    await page.getByLabel('Entrega', { exact: true }).check();
    await expect(page.getByText('Entrega: escolha o cliente.')).toBeVisible();
    await expect(receber).toBeDisabled();
    await page.getByLabel('Cliente', { exact: true }).selectOption({ label: 'Elisa Rocha, (51) 98765-4321' });
    await expect(page.getByText('Entrega: escolha o endereço.')).toBeVisible();
    await expect(receber).toBeDisabled();
    await page.getByLabel('Endereço da entrega').selectOption({ label: 'Rua das Flores, 120 - Centro' });
    await expect(receber).toBeEnabled();
    await expect(page.getByText('Taxa de entrega: R$ 5,00')).toBeVisible();
    await receberEmDinheiro(page, 'R$ 12,00');
    await expect(page.getByText(/^Pedido .* recebido\./)).toBeVisible();
    await expect(page.getByLabel('Balcão')).toBeChecked();

    // Retirada: não pede cliente nem endereço; pedido por telefone paga no Caixa ao retirar.
    await refri.click();
    await page.getByLabel('Retirada').check();
    await expect(page.getByLabel('Endereço da entrega')).toHaveCount(0);
    await page.getByRole('button', { name: 'Paga na retirada' }).click();
    await expect(page.getByText(/^Pedido .* lançado\. O cliente paga no Caixa ao retirar\./)).toBeVisible();
    await expect(
        page.getByRole('banner', { name: 'Trilho' }).getByText('0 vendas a sincronizar', { exact: true }),
    ).toBeVisible({ timeout: 30_000 });
    await page.goto('/caixa');
    await expect(
        page.getByRole('list', { name: 'Retiradas' }).getByRole('button', { name: /^Receber e marcar retirado/ }),
    ).toHaveCount(1);

    await page.goto('/entregas');
    const entregas = page.getByRole('list', { name: 'Entregas' }).getByRole('listitem');
    // A retirada vai para o painel de senhas; Entregas é só delivery.
    await expect(entregas).toHaveCount(1);
    const daElisa = entregas.filter({ hasText: 'Rua das Flores, 120' });
    await expect(daElisa).toContainText('Elisa Rocha');
    await expect(entregas.filter({ hasText: 'Retirada' })).toHaveCount(0);

    // H108: o endereço abre no mapa e o telefone abre a conversa no WhatsApp.
    await expect(daElisa.getByRole('link', { name: /^Abrir no mapa: Rua das Flores, 120/ })).toHaveAttribute(
        'href',
        /^https:\/\/www\.google\.com\/maps\/search\/\?api=1&query=Rua%20das%20Flores%2C%20120/,
    );
    await expect(daElisa.getByRole('link', { name: /^WhatsApp de Elisa Rocha/ })).toHaveAttribute(
        'href',
        'https://wa.me/5551987654321',
    );

    // H113: entregue, a entrega entra no acerto do dia do entregador com a taxa.
    await expect(page.getByRole('region', { name: 'Acerto do dia' })).toHaveCount(0);
    await daElisa.getByLabel('Entregador').selectOption({ label: 'Carlos Moto' });
    await daElisa.getByRole('button', { name: 'Começar preparo' }).click();

    // H142: o link vai ao WhatsApp do entregador; ele abre sem login e marca "Saí" e "Entreguei".
    const paraOEntregador = daElisa.getByRole('link', { name: 'Mandar o link ao entregador' });
    const mensagem = new URL((await paraOEntregador.getAttribute('href'))!);
    expect(mensagem.pathname).toBe('/5551999990000');
    const link = new URL(mensagem.searchParams.get('text')!.match(/https?:\S+/)![0]);
    const rua = await page.context().browser()!.newContext();
    const entregador = await rua.newPage();
    await entregador.goto(link.pathname);
    await expect(entregador.getByRole('heading', { name: /^Pedido / })).toBeVisible();
    await expect(entregador.getByRole('link', { name: /Rua das Flores, 120/ })).toBeVisible();
    await expect(entregador.getByRole('region', { name: 'Cobrança' })).toContainText('R$ 12,00');
    await entregador.getByRole('button', { name: 'Saí' }).click();
    await entregador.getByRole('button', { name: 'Entreguei' }).click();
    await expect(entregador.getByText('Entrega concluída. Este link não vale mais.')).toBeVisible();
    await expect(entregador.getByText(/Rua das Flores/)).toHaveCount(0);
    await rua.close();

    await page.reload();
    await expect(daElisa).toContainText('Entregue');
    const acerto = page.getByRole('region', { name: 'Acerto do dia' });
    await expect(acerto.getByRole('row', { name: /^Carlos Moto/ }).getByRole('cell')).toHaveText(['1', 'R$ 5,00']);
});

test('H116: cliente novo com endereço sem sair do PDV; o pedido montado continua', async ({ page }) => {
    await lojaPropria(page);
    await page.goto('/entrega');
    await page.getByLabel('Taxa fixa', { exact: true }).check();
    await page.getByLabel('Taxa fixa (R$)').fill('5,00');
    await page.getByRole('button', { name: 'Salvar entrega' }).click();
    await expect(page.getByText('Entrega salva.', { exact: true })).toBeVisible();
    await abrirCaixa(page);

    await page.goto('/pdv');
    await page
        .getByRole('list', { name: 'Produtos' })
        .getByRole('button', { name: /^Refrigerante lata/ })
        .click();
    await page.getByLabel('Entrega', { exact: true }).check();
    await expect(page.getByText('Entrega: cadastre o cliente em "Novo cliente".')).toBeVisible();

    await page.getByRole('button', { name: 'Novo cliente' }).click();
    const novo = page.getByRole('form', { name: 'Novo cliente' });
    await novo.getByLabel('Nome do cliente').fill('Elisa Rocha');
    await novo.getByLabel('Telefone do cliente').fill('(51) 98765-4321');
    await novo.getByLabel('Rua ou avenida').fill('Rua das Flores');
    await novo.getByLabel('Número').fill('120');
    await novo.getByLabel('Bairro').fill('Centro');
    await novo.getByLabel('Cidade').fill('Porto Alegre');
    await novo.getByRole('button', { name: 'Salvar cliente' }).click();

    await expect(novo).toHaveCount(0);
    await expect(page.getByLabel('Cliente', { exact: true }).locator('option:checked')).toHaveText(
        'Elisa Rocha, (51) 98765-4321',
    );
    await expect(page.getByLabel('Endereço da entrega').locator('option:checked')).toHaveText(
        'Rua das Flores, 120 - Centro',
    );
    await expect(
        page
            .getByRole('region', { name: 'Pedido em aberto' })
            .getByRole('listitem')
            .filter({ hasText: 'Refrigerante lata' }),
    ).toBeVisible();
    await receberEmDinheiro(page, 'R$ 12,00');
    await expect(page.getByText(/^Pedido .* recebido\./)).toBeVisible();
});

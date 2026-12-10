// H70 a H73: mapa de mesas, garçom lançando pelo celular, comanda por pessoa e conta dividida em
// partes até a mesa ficar livre. Loja própria (C-011).

import { expect, test, type Page } from './base';

import { abrirCaixa, lojaPropria } from './ajuda';

// Cada teste tem a própria loja (e o próprio servidor, quando desliga): rodam em paralelo.
test.describe.configure({ mode: 'parallel' });

const avisos = (page: Page) => page.getByRole('region', { name: /^Avisos/ });

/** Cadastra a mesa "1" no mapa e abre; termina na página da mesa. */
async function abrirMesa(page: Page) {
    await page.goto('/mesas');
    await page.getByLabel('Nova mesa').fill('1');
    await page.getByRole('button', { name: 'Cadastrar mesa' }).click();
    const mesa = page.getByRole('list', { name: 'Mapa de mesas' }).getByRole('listitem');
    await expect(mesa).toContainText('Livre');
    await mesa.getByRole('button', { name: 'Abrir mesa 1' }).click();
    await expect(mesa).toContainText('Ocupada');
    await mesa.getByRole('link', { name: 'Ver mesa 1' }).click();
    await expect(page.getByRole('heading', { level: 1, name: 'Mesa 1' })).toBeVisible();
}

test('H70 e H71: garçom abre a mesa no mapa e lança item com opção pelo celular; a cozinha recebe', async ({
    page,
}) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await lojaPropria(page, { nome: 'X-Burger', preco: '20,00' });
    await page
        .getByRole('region', { name: 'Produtos por categoria' })
        .getByRole('link', { name: /X-Burger/ })
        .click();
    await page.getByRole('button', { name: 'Adicionar grupo de opções' }).click();
    await page.getByLabel('Nome do grupo').fill('Ponto da carne');
    await page.getByLabel('Mínimo de escolhas').fill('1');
    await page.getByLabel('Máximo de escolhas').fill('1');
    await page.getByRole('button', { name: 'Adicionar opção' }).click();
    await page.getByLabel('Nome da opção 1', { exact: true }).fill('Ao ponto');
    await page.getByRole('button', { name: 'Adicionar opção' }).click();
    await page.getByLabel('Nome da opção 2', { exact: true }).fill('Bem passado');
    await page.getByRole('button', { name: 'Criar grupo' }).click();
    await expect(page.getByRole('region', { name: 'Adicionais e opções' })).toContainText('Ao ponto, Bem passado');

    await abrirMesa(page);
    await page.getByRole('button', { name: 'Lançar X-Burger' }).click();
    const montar = page.getByRole('region', { name: 'Montar X-Burger' });
    const adicionar = montar.getByRole('button', { name: 'Adicionar R$ 20,00' });
    await expect(adicionar).toBeDisabled();
    await montar.getByLabel('Ao ponto').check();
    await montar.getByLabel('Observação').fill('sem cebola');
    await adicionar.click();

    await expect(page.getByRole('region', { name: 'A enviar' })).toContainText('X-Burger (Ao ponto)');
    await page.getByRole('button', { name: 'Enviar à cozinha R$ 20,00' }).click();
    await expect(avisos(page)).toContainText(/Pedido .* enviado à cozinha\./);
    const comanda = page.getByRole('region', { name: 'Comanda Mesa' });
    await expect(comanda).toContainText('1 X-Burger (Ao ponto)');
    await expect(comanda).toContainText('R$ 20,00');

    await page.goto('/cozinha');
    const fila = page.getByRole('list', { name: 'Fila da cozinha' });
    await expect(fila).toContainText('X-Burger');
    await expect(fila).toContainText('Ao ponto');
    await expect(fila).toContainText('Obs.: sem cebola');

    await page.goto('/mesas');
    const mesa = page.getByRole('list', { name: 'Mapa de mesas' }).getByRole('listitem');
    await expect(mesa).toContainText('Ocupada');
    await expect(mesa).toContainText('R$ 20,00');
});

test('H72 e H73: comanda por pessoa e conta dividida, paga em partes até a mesa ficar livre', async ({ page }) => {
    await lojaPropria(page);
    await abrirCaixa(page);
    await abrirMesa(page);

    await page.getByLabel('Comanda separada para').fill('Ana');
    await page.getByRole('button', { name: 'Separar comanda' }).click();
    const lancarNa = page.getByRole('group', { name: 'Lançar na comanda' });
    await expect(lancarNa.getByLabel('Ana')).toBeVisible();

    // Dois refrigerantes na comanda da mesa e um na da Ana.
    const refri = page.getByRole('button', { name: 'Lançar Refrigerante lata' });
    await refri.click();
    await refri.click();
    await page.getByRole('button', { name: 'Enviar à cozinha R$ 14,00' }).click();
    await expect(page.getByRole('region', { name: 'Comanda Mesa' })).toContainText(/Falta pagar\s*R\$ 14,00/);
    await lancarNa.getByLabel('Ana').check();
    await refri.click();
    await expect(page.getByRole('heading', { name: 'A enviar para Ana' })).toBeVisible();
    await page.getByRole('button', { name: 'Enviar à cozinha R$ 7,00' }).click();
    await expect(page.getByRole('region', { name: 'Comanda Ana' })).toContainText(/Falta pagar\s*R\$ 7,00/);

    const conta = page.getByRole('region', { name: 'Conta', exact: true });
    const falta = conta.getByText(/^Falta pagar:/);
    const valor = conta.getByLabel('Valor desta parte (R$)');
    await expect(falta).toHaveText('Falta pagar: R$ 21,00');

    // Por pessoa: só a comanda da Ana.
    await conta.getByRole('combobox', { name: /^Pagar/ }).selectOption({ label: 'Ana: R$ 7,00' });
    await expect(falta).toHaveText('Falta pagar: R$ 7,00');
    await valor.fill('7,00');
    await conta.getByRole('button', { name: 'Receber R$ 7,00' }).click();
    await expect(avisos(page)).toContainText('Pagamento registrado.');
    await expect(falta).toHaveText('Falta pagar: R$ 0,00');
    await expect(conta).toContainText('Nada a pagar nesta comanda.');
    await conta.getByRole('combobox', { name: /^Pagar/ }).selectOption({ label: 'Mesa inteira' });
    await expect(falta).toHaveText('Falta pagar: R$ 14,00');

    // Igual em três: os centavos que sobram ficam na primeira parte.
    await conta.getByText('Dividir igual').click();
    await conta.getByLabel('Pessoas').fill('3');
    const partes = conta.getByRole('list', { name: 'Partes iguais' }).getByRole('button');
    await expect(partes).toHaveText(['Parte 1: R$ 4,68', 'Parte 2: R$ 4,66', 'Parte 3: R$ 4,66']);
    await partes.first().click();
    await expect(valor).toHaveValue('4,68');
    await conta.getByRole('button', { name: 'Receber R$ 4,68' }).click();
    await expect(falta).toHaveText('Falta pagar: R$ 9,32');

    // Por item, em dinheiro com troco.
    await conta.getByText('Dividir por item').click();
    await conta
        .getByRole('checkbox', { name: /Refrigerante lata/ })
        .first()
        .check();
    await conta.getByRole('button', { name: 'Usar a soma: R$ 7,00' }).click();
    await expect(valor).toHaveValue('7,00');
    await conta.getByLabel('Recebido em dinheiro (R$)').fill('10,00');
    await conta.getByRole('button', { name: 'Receber R$ 7,00' }).click();
    await expect(falta).toHaveText('Falta pagar: R$ 2,32');

    // O resto no cartão libera a mesa.
    await conta.getByLabel('Cartão').check();
    await valor.fill('2,32');
    await conta.getByLabel('Bandeira').fill('Visa');
    await conta.getByRole('button', { name: 'Receber R$ 2,32' }).click();
    await expect(avisos(page)).toContainText('Conta paga. A mesa está livre.');
    await expect(page).toHaveURL(/\/mesas$/);
    await expect(page.getByRole('list', { name: 'Mapa de mesas' }).getByRole('listitem')).toContainText('Livre');
});

test('H122: pelo QR a mesa chama o garçom; a tela Mesas mostra o chamado escrito e "Atendido" limpa', async ({
    page,
    browser,
}) => {
    await lojaPropria(page);
    await page.goto('/cardapio-digital');
    await page.getByRole('button', { name: 'Publicar cardápio' }).click();
    await page.goto('/mesas');
    await page.getByLabel('Nova mesa').fill('4');
    await page.getByRole('button', { name: 'Cadastrar mesa' }).click();
    const mesa = page.getByRole('list', { name: 'Mapa de mesas' }).getByRole('listitem');
    await expect(mesa).toContainText('Livre');
    await page.reload();
    const { props } = JSON.parse(
        await page
            .locator('script[data-page="app"]')
            .textContent()
            .then((texto) => texto!),
    ) as { props: { cardapio: string; mesas: { codigo: string }[] } };

    const cliente = await browser.newPage();
    await cliente.goto(`${new URL(props.cardapio).pathname}?mesa=${props.mesas[0].codigo}`);
    // Mesa livre: quem tem a foto do QR não chama de fora.
    await cliente.getByRole('button', { name: 'Chamar garçom' }).click();
    await expect(cliente.getByRole('alert')).toHaveText('Mesa fechada. Peça ao garçom para abrir a mesa.');
    await mesa.getByRole('button', { name: 'Abrir mesa 4' }).click();
    await expect(mesa).toContainText('Ocupada');

    await cliente.getByRole('button', { name: 'Chamar garçom' }).click();
    await expect(cliente.getByRole('status').filter({ hasText: 'Garçom chamado. Já vem.' })).toBeVisible();
    await expect(cliente.getByRole('button', { name: 'Chamar garçom' })).toHaveCount(0);

    // Sem tempo real no teste, a tela relê sozinha.
    await expect(mesa.getByRole('status')).toHaveText('Chamou o garçom', { timeout: 20_000 });
    await mesa.getByRole('button', { name: 'Atendido na mesa 4' }).click();
    await expect(mesa.getByRole('status')).toHaveCount(0);
    await cliente.reload();
    await expect(cliente.getByRole('button', { name: 'Pedir a conta' })).toBeVisible();
    await cliente.close();
});

test('H125: a dona liga a taxa de serviço; ela entra na conta e sai se o cliente não aceitar', async ({ page }) => {
    await lojaPropria(page);
    await abrirCaixa(page);
    await page.goto('/configuracoes');
    const taxa = page.getByRole('form', { name: 'Taxa de serviço' });
    await taxa.getByLabel('Taxa de serviço (%)').fill('10');
    await taxa.getByRole('button', { name: 'Salvar taxa' }).click();
    await expect(avisos(page)).toContainText('Taxa de serviço salva.');
    await abrirMesa(page);

    const refri = page.getByRole('button', { name: 'Lançar Refrigerante lata' });
    await refri.click();
    await refri.click();
    await page.getByRole('button', { name: 'Enviar à cozinha R$ 14,00' }).click();
    const comanda = page.getByRole('region', { name: 'Comanda Mesa' });
    await expect(comanda).toContainText(/Taxa de serviço \(10%, opcional\)\s*1,40/);
    await expect(comanda).toContainText(/Falta pagar\s*R\$ 15,40/);
    const conta = page.getByRole('region', { name: 'Conta', exact: true });
    await expect(conta.getByText(/^Falta pagar:/)).toHaveText('Falta pagar: R$ 15,40');

    await comanda.getByRole('button', { name: 'O cliente não aceita a taxa de serviço: Mesa' }).click();
    await expect(avisos(page)).toContainText('Taxa de serviço tirada desta conta.');
    await expect(comanda).toContainText('Sem taxa de serviço: o cliente não aceitou.');
    await expect(conta.getByText(/^Falta pagar:/)).toHaveText('Falta pagar: R$ 14,00');
    await conta.getByLabel('Valor desta parte (R$)').fill('14,00');
    await conta.getByRole('button', { name: 'Receber R$ 14,00' }).click();
    await expect(avisos(page)).toContainText('Conta paga. A mesa está livre.');
});

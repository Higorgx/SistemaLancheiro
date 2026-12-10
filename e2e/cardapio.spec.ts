// H64 e H65: o cliente abre o cardápio publicado e monta o pedido com opções, adicionais,
// observação e combo; opção obrigatória incompleta não deixa adicionar. Não confirma o pedido: a Lancheria
// do Zé é dividida com outros testes (C-011), e a confirmação tem teste de integração.

import { expect, test } from './base';

import { USUARIOS, entrar, lojaPropria } from './ajuda';

test('H65: cliente monta o pedido no cardápio publicado', async ({ page, browser }) => {
    await entrar(page, USUARIOS.proprietarioZe);
    await page.goto('/cardapio-digital');
    const publicar = page.getByRole('button', { name: 'Publicar cardápio' });
    if (await publicar.isVisible()) await publicar.click();
    const link = await page.getByRole('link', { name: /\/cardapio\/[^?]*$/ }).textContent();
    await expect(page.getByRole('img', { name: 'QR Code do cardápio digital' })).toBeVisible();

    const cliente = await browser.newPage();
    await cliente.goto(new URL(link!).pathname);
    await expect(cliente.getByRole('heading', { name: 'Lancheria do Zé', level: 1 })).toBeVisible();

    await cliente.getByRole('button', { name: 'Adicionar X-Salada' }).click();
    const adicionar = cliente.getByRole('button', { name: /^Adicionar R\$/ });
    await expect(adicionar).toBeDisabled();
    await expect(cliente.getByText(/Falta escolher: Ponto da carne/)).toBeVisible();
    await cliente.getByLabel(/Ao ponto/).check();
    await cliente
        .getByRole('group', { name: /Adicionais/ })
        .getByRole('checkbox')
        .first()
        .check();
    await cliente.getByLabel('Observação').fill('sem cebola');
    await expect(adicionar).toBeEnabled();
    await adicionar.click();

    await expect(cliente.getByText(/^1 item ·/)).toBeVisible();

    // Combo: mostra o que inclui e pede a bebida antes de adicionar.
    await cliente.getByRole('button', { name: 'Adicionar Combo X-Burger' }).click();
    const combo = cliente.getByRole('region', { name: 'Montar Combo X-Burger' });
    await expect(combo).toContainText('Inclui 1 X-Burger, 1 Batata frita.');
    await expect(combo.getByRole('button', { name: 'Adicionar R$ 39,00' })).toBeDisabled();
    await combo.getByRole('radio', { name: /^Suco natural/ }).check();
    await combo.getByRole('button', { name: 'Adicionar R$ 41,00' }).click();
    await expect(cliente.getByText(/^2 itens ·/)).toBeVisible();

    await cliente.getByRole('button', { name: 'Ver pedido' }).click();
    const comanda = cliente.getByRole('region', { name: 'Seu pedido' });
    await expect(comanda).toContainText('X-Salada');
    await expect(comanda).toContainText('Ao ponto');
    await expect(comanda).toContainText('sem cebola');
    await expect(comanda).toContainText('Combo X-Burger');
    await expect(comanda).toContainText('1 X-Burger');
    await expect(comanda).toContainText('Suco natural');
    // Sem dizer como vai pagar, não confirma.
    const confirmar = cliente.getByRole('button', { name: /^Confirmar pedido R\$/ });
    await expect(confirmar).toBeDisabled();
    await cliente.getByLabel(/Cartão de crédito ou débito/).check();
    // Na retirada, o nome é para o painel de senhas chamar.
    await expect(confirmar).toBeDisabled();
    await cliente.getByLabel('Seu nome').fill('Marina');
    await expect(confirmar).toBeEnabled();
    await cliente.close();
});

test('H120: a loja pausa os pedidos e define o horário; fechado, o cliente monta o pedido mas não confirma', async ({
    page,
    browser,
}) => {
    await lojaPropria(page);
    await page.goto('/cardapio-digital');
    await page.getByRole('button', { name: 'Publicar cardápio' }).click();
    const link = new URL((await page.getByRole('link', { name: /\/cardapio\/[^?]*$/ }).textContent())!).pathname;
    const agora = page.getByRole('region', { name: 'Pedidos agora' });
    await expect(agora.getByRole('status')).toHaveText('Aberto agora.');
    // Pausar e retomar pedem confirmação (H180 CA4).
    await agora.getByRole('button', { name: 'Pausar até eu voltar' }).click();
    await page.getByRole('alertdialog').getByRole('button', { name: 'Pausar até eu voltar' }).click();
    await expect(agora.getByRole('status')).toHaveText('Pedidos pausados.');

    const cliente = await browser.newPage();
    await cliente.goto(link);
    await expect(cliente.getByRole('banner').getByRole('status')).toHaveText('Pedidos pausados');
    await cliente.getByRole('button', { name: 'Adicionar Refrigerante lata' }).click();
    await cliente.getByRole('button', { name: 'Ver pedido' }).click();
    await cliente.getByLabel(/Cartão de crédito ou débito/).check();
    const confirmar = cliente.getByRole('button', { name: /^Confirmar pedido R\$/ });
    await expect(confirmar).toBeDisabled();
    await expect(confirmar).toHaveAccessibleDescription(
        'Pedidos pausados. Dá para montar o pedido, mas não confirmar agora.',
    );

    await agora.getByRole('button', { name: 'Retomar pedidos' }).click();
    await page.getByRole('alertdialog').getByRole('button', { name: 'Retomar pedidos' }).click();
    await expect(agora.getByRole('status')).toHaveText('Aberto agora.');

    // Horário só daqui a três dias: fechado hoje, dizendo quando abre.
    const hoje = new Date(new Date().toLocaleString('en-US', { timeZone: 'America/Sao_Paulo' })).getDay();
    const dia = ['domingo', 'segunda', 'terça', 'quarta', 'quinta', 'sexta', 'sábado'][(hoje + 3) % 7];
    // Os dias e horários ficam em Configurações, na abertura da loja (H180 CA1).
    await page.goto('/configuracoes');
    const horario = page.getByRole('region', { name: 'Dias e horários' });
    await horario.getByRole('button', { name: `Incluir horário de ${dia}` }).click();
    await horario.getByRole('button', { name: 'Salvar horário' }).click();
    await expect(page.getByText('Horário salvo.', { exact: true })).toBeVisible();
    await page.goto('/cardapio-digital');
    await expect(agora.getByRole('status')).toHaveText(`Fechado. Abre ${dia} às 18:00.`);
    await cliente.reload();
    await expect(cliente.getByRole('banner').getByRole('status')).toHaveText(`Fechado. Abre ${dia} às 18:00`);
    await cliente.close();
});

test('H121: entrega abaixo do pedido mínimo mostra quanto falta e não confirma', async ({ page, browser }) => {
    await lojaPropria(page);
    await page.goto('/entrega');
    await page.getByLabel('Taxa fixa', { exact: true }).check();
    await page.getByLabel('Taxa fixa (R$)').fill('5,00');
    await page.getByLabel('Pedido mínimo para entrega (R$)').fill('20,00');
    await page.getByRole('button', { name: 'Salvar entrega' }).click();
    await expect(page.getByText('Entrega salva.', { exact: true })).toBeVisible();
    await expect(page.getByLabel('Pedido mínimo para entrega (R$)')).toHaveValue('20,00');
    await page.goto('/cardapio-digital');
    await page.getByRole('button', { name: 'Publicar cardápio' }).click();
    const link = new URL((await page.getByRole('link', { name: /\/cardapio\/[^?]*$/ }).textContent())!).pathname;

    const cliente = await browser.newPage();
    await cliente.goto(link);
    await cliente.getByRole('button', { name: 'Adicionar Refrigerante lata' }).click();
    await cliente.getByRole('button', { name: 'Ver pedido' }).click();
    await cliente.getByLabel(/Cartão de crédito ou débito/).check();
    await expect(cliente.getByText('Pedido mínimo para entrega: R$ 20,00. Faltam R$ 13,00.')).toBeVisible();
    await expect(cliente.getByRole('button', { name: /^Confirmar pedido R\$/ })).toBeDisabled();
    await cliente.getByRole('button', { name: 'Mais um Refrigerante lata' }).click();
    await cliente.getByRole('button', { name: 'Mais um Refrigerante lata' }).click();
    await expect(cliente.getByText(/^Pedido mínimo para entrega/)).toHaveCount(0);
    await cliente.close();
});

test('H124: pedir de novo refaz o último pedido e tira o que ficou indisponível', async ({ page, browser }) => {
    await lojaPropria(page);
    await page.goto('/cardapio-digital');
    await page.getByRole('button', { name: 'Publicar cardápio' }).click();
    const link = new URL((await page.getByRole('link', { name: /\/cardapio\/[^?]*$/ }).textContent())!).pathname;

    const cliente = await browser.newPage();
    await cliente.goto(link);
    await cliente.getByRole('button', { name: 'Adicionar Refrigerante lata' }).click();
    await cliente.getByRole('button', { name: 'Ver pedido' }).click();
    await cliente.getByRole('button', { name: 'Mais um Refrigerante lata' }).click();
    await cliente.getByText('Retirar no balcão').click();
    // Link do delivery: levar na mesa só aparece pelo QR do balcão.
    await expect(cliente.getByText('Levem na minha mesa')).toHaveCount(0);
    await cliente.getByLabel(/Cartão de crédito ou débito/).check();
    await expect(cliente.getByRole('button', { name: /^Confirmar pedido R\$/ })).toBeDisabled();
    await cliente.getByLabel('Seu nome').fill('Marina');
    // H149: na retirada, o celular é opcional; se vier, com DDD.
    await cliente.getByLabel('Celular com DDD (opcional)').fill('(51) 9999');
    await expect(cliente.getByText('Informe o celular com DDD, como (51) 99999-0000.')).toBeVisible();
    await expect(cliente.getByRole('button', { name: /^Confirmar pedido R\$/ })).toBeDisabled();
    await cliente.getByLabel('Celular com DDD (opcional)').fill('(51) 99999-0000');
    await cliente.getByRole('button', { name: /^Confirmar pedido R\$/ }).click();

    await cliente.getByRole('link', { name: 'Pedir de novo' }).click();
    await expect(cliente.getByText(/^2 itens ·/)).toBeVisible();

    await page.goto('/produtos');
    await page
        .getByRole('link', { name: /^Refrigerante lata/ })
        .first()
        .click();
    // A lista também tem "Disponível para venda" (produto novo): espera a ficha do produto abrir.
    await expect(page.getByRole('heading', { level: 1, name: 'Refrigerante lata' })).toBeVisible();
    await page.getByLabel('Disponível para venda').uncheck();
    await page.getByRole('button', { name: 'Salvar produto' }).click();
    await expect(page.getByRole('button', { name: 'Salvar produto' })).toBeDisabled();

    await cliente.goto(`${link}?de_novo=1`);
    await expect(cliente.getByText('Não estão disponíveis agora e saíram do pedido: Refrigerante lata.')).toBeVisible();
    await expect(cliente.getByText(/^\d+ ite(m|ns) ·/)).toHaveCount(0);
    await cliente.close();
});

test('H147: o dono escolhe o limite de pedidos dentro da faixa', async ({ page }) => {
    await lojaPropria(page);
    await page.goto('/cardapio-digital');
    const limites = page.getByRole('form', { name: 'Limite de pedidos' });
    await limites.getByLabel('Pedidos por minuto na loja toda').fill('200');
    await limites.getByRole('button', { name: 'Salvar limites' }).click();
    await expect(limites.getByText('Use de 10 a 120 pedidos por minuto.')).toBeVisible();
    await limites.getByLabel('Pedidos por minuto na loja toda').fill('60');
    await limites.getByLabel('Pedidos por minuto do mesmo aparelho').fill('5');
    await limites.getByRole('button', { name: 'Salvar limites' }).click();
    await expect(page.getByText('Limites de pedidos salvos.').first()).toBeVisible();
    await page.reload();
    await expect(limites.getByLabel('Pedidos por minuto na loja toda')).toHaveValue('60');
});

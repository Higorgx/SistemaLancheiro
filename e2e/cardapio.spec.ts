// H64 e H65: o cliente abre o cardápio publicado e monta o pedido com opções, adicionais e
// observação; opção obrigatória incompleta não deixa adicionar. Não confirma o pedido: a Lancheria
// do Zé é dividida com outros testes (C-011), e a confirmação tem teste de integração.

import { expect, test } from './base';

import { USUARIOS, entrar } from './ajuda';

test('H65: cliente monta o pedido no cardápio publicado', async ({ page, browser }) => {
    await entrar(page, USUARIOS.proprietarioZe);
    await page.goto('/cardapio-digital');
    const publicar = page.getByRole('button', { name: 'Publicar cardápio' });
    if (await publicar.isVisible()) await publicar.click();
    const link = await page.getByRole('link', { name: /\/cardapio\// }).textContent();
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
    await cliente.getByRole('button', { name: 'Ver pedido' }).click();
    const comanda = cliente.getByRole('region', { name: 'Seu pedido' });
    await expect(comanda).toContainText('X-Salada');
    await expect(comanda).toContainText('Ao ponto');
    await expect(comanda).toContainText('sem cebola');
    await expect(cliente.getByRole('button', { name: /^Confirmar pedido R\$/ })).toBeEnabled();
    await cliente.close();
});

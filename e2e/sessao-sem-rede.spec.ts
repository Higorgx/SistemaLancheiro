// C-005 (D-59): a cópia do PDV guardada para uso sem internet é da última pessoa que entrou neste
// aparelho. Quando a sessão acaba e o aparelho mostra o login, a cópia some: sem rede, o próximo
// operador não abre o PDV com o nome e o e-mail de quem estava antes. Loja própria (C-011).

import { expect, test, type Page } from './base';

import { abrirCaixa, lojaPropria } from './ajuda';

/** O que o service worker guardou para o /pdv, ou null. */
const copiaDoPdv = (page: Page) =>
    page.evaluate(async () => {
        const guardada = await (await caches.open('paginas-html')).match('/pdv');
        return guardada ? guardada.text() : null;
    });

test('C-005: sessão vencida leva ao login, que apaga a cópia do PDV com os dados de quem saiu', async ({
    page,
    context,
}) => {
    const { email } = await lojaPropria(page);
    await abrirCaixa(page);
    await page.goto('/pdv');
    await page.evaluate(() => navigator.serviceWorker.ready);
    // Navegação completa com o worker no controle: é ela que guarda a cópia.
    await page.reload();
    expect(await page.evaluate(() => navigator.serviceWorker.controller !== null)).toBe(true);
    await expect(page.getByRole('banner', { name: 'Trilho' })).toContainText('Operador: Dona da Loja Própria');
    await expect.poll(() => copiaDoPdv(page)).toContain(email);

    // A sessão vence sem a pessoa sair: com internet, o PDV leva ao login.
    await context.clearCookies();
    await page.goto('/pdv');
    await expect(page.getByRole('button', { name: 'Entrar' })).toBeVisible();
    await expect.poll(async () => (await copiaDoPdv(page)) ?? '').not.toContain(email);

    // Sem rede, o PDV não abre com o nome de quem estava antes: sem a cópia, o worker não tem o que
    // servir e a navegação falha (ou mostra o login guardado no lugar); com a cópia, o trilho dela
    // apareceria aqui.
    await context.setOffline(true);
    await page.goto('/pdv').catch(() => null);
    await expect(page.getByRole('banner', { name: 'Trilho' })).toHaveCount(0);
    await expect(page.getByText('Dona da Loja Própria')).toHaveCount(0);
    await context.setOffline(false);
});

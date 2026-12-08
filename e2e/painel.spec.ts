// H18: instalar o aplicativo e painel inicial com estados (RF-01, RNF-15).

import { expect, test, type Page } from '@playwright/test';

import { entrar, USUARIOS } from './ajuda';

// O Chrome só oferece instalação com critérios que o teste não controla; o evento é simulado.
async function oferecerInstalacao(page: Page) {
    await page.evaluate(() => {
        const evento = new Event('beforeinstallprompt', { cancelable: true }) as Event & {
            prompt: () => Promise<void>;
        };
        evento.prompt = async () => {
            (window as unknown as { pediuInstalar: number }).pediuInstalar =
                ((window as unknown as { pediuInstalar?: number }).pediuInstalar ?? 0) + 1;
        };
        window.dispatchEvent(evento);
    });
}

test('CA1: o painel mostra "Instalar o Lancheiro" quando o navegador oferece e esconde depois de instalado', async ({
    page,
}) => {
    await entrar(page, USUARIOS.proprietarioZe);
    const botao = page.getByRole('main').getByRole('button', { name: 'Instalar o Lancheiro' });

    await oferecerInstalacao(page);
    await botao.click();
    await expect
        .poll(() => page.evaluate(() => (window as unknown as { pediuInstalar: number }).pediuInstalar))
        .toBe(1);
    await expect(botao).toHaveCount(0);

    await oferecerInstalacao(page);
    await expect(botao).toBeVisible();
    await page.evaluate(() => window.dispatchEvent(new Event('appinstalled')));
    await expect(botao).toHaveCount(0);
});

test('CA2: a loja sem produtos vê o nome da loja e o próximo passo', async ({ page }) => {
    await entrar(page, USUARIOS.proprietarioCentro);
    await expect(page.getByRole('main').getByText('Hamburgueria Centro', { exact: true })).toBeVisible();

    const primeiro = page.getByRole('region', { name: 'Primeiros passos' }).getByRole('listitem').first();
    await expect(primeiro).toContainText('Cadastrar o primeiro produto');
    await expect(primeiro.locator('[data-estado]')).toHaveText('Próximo passo');
    await expect(page.getByText('Próximo passo', { exact: true })).toHaveCount(1);
});

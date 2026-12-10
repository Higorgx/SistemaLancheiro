// Segundo fator no login (pedido do usuário, 2026-12-10): "Manter conectado", código pelo e-mail para
// quem perdeu o aplicativo e "Lembrar deste aparelho por 30 dias", que pula o código neste aparelho.

import { createHmac } from 'node:crypto';

import { expect, test } from './base';

import { lojaPropria, sair } from './ajuda';

/** Código TOTP (RFC 6238) do passo dado, como o aplicativo autenticador calcula. */
function totp(segredo: string, passo: number) {
    const alfabeto = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ234567';
    const bits = [...segredo].map((letra) => alfabeto.indexOf(letra).toString(2).padStart(5, '0')).join('');
    const chave = Buffer.from(bits.match(/.{8}/g)!.map((byte) => parseInt(byte, 2)));
    const contador = Buffer.alloc(8);
    contador.writeBigInt64BE(BigInt(passo));
    const hash = createHmac('sha1', chave).update(contador).digest();
    const inicio = hash[hash.length - 1] & 0x0f;
    return String((hash.readUInt32BE(inicio) & 0x7fffffff) % 1_000_000).padStart(6, '0');
}

test('código pelo e-mail e aparelho lembrado por 30 dias', async ({ page }) => {
    const { email } = await lojaPropria(page);
    await page.goto('/seguranca');
    const segredo = (await page.locator('code').first().textContent())!.trim();
    const passo = Math.floor(Date.now() / 30_000);
    await page.getByLabel('Código do aplicativo').fill(totp(segredo, passo));
    await page.getByRole('button', { name: 'Ativar segundo fator' }).click();
    await expect(page.getByText(/ativ/i).first()).toBeVisible();
    await sair(page, 'Dona da Loja Própria');

    await page.getByLabel('E-mail').fill(email);
    await page.getByLabel('Senha').fill('senha-da-loja');
    await page.getByLabel('Manter conectado neste aparelho').check();
    await page.getByRole('button', { name: 'Entrar' }).click();
    await expect(page.getByRole('heading', { name: 'Código de acesso' })).toBeVisible();

    await page.getByRole('button', { name: 'Enviar código de autenticação por e-mail' }).click();
    await expect(page.getByText('Mandamos um código para o seu e-mail.').first()).toBeVisible();
    await expect(page.getByRole('button', { name: /Enviar de novo em \d+ s/ })).toBeDisabled();

    // O passo seguinte vale (um de tolerância) e é mais novo que o da ativação.
    await page.getByLabel('Código', { exact: true }).fill(totp(segredo, passo + 1));
    await page.getByLabel('Lembrar deste aparelho por 30 dias').check();
    await page.getByRole('button', { name: 'Entrar' }).click();
    await expect(page.getByRole('heading', { level: 1, name: 'Painel' })).toBeVisible();

    // Neste aparelho, só a senha.
    await sair(page, 'Dona da Loja Própria');
    await page.getByLabel('E-mail').fill(email);
    await page.getByLabel('Senha').fill('senha-da-loja');
    await page.getByRole('button', { name: 'Entrar' }).click();
    await expect(page.getByRole('heading', { level: 1, name: 'Painel' })).toBeVisible();
});

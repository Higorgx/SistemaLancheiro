import { expect, test, type Page } from '@playwright/test';

import { USUARIOS, entrar } from './ajuda';

interface Evento {
    id: string;
    estado: string;
    motivo?: string | null;
}

const lojaAtiva = (page: Page) =>
    page.evaluate(
        () =>
            (
                JSON.parse(document.querySelector('script[data-page="app"]')!.textContent!) as {
                    props: { auth: { loja: { id: number } } };
                }
            ).props.auth.loja.id,
    );

// Grava na fila local como o PDV fará ao registrar uma ação sem internet.
const gravarPendente = (page: Page, evento: Record<string, unknown>) =>
    page.evaluate(
        (evento) =>
            new Promise<void>((resolver, rejeitar) => {
                const pedido = indexedDB.open('lancheiro', 1);
                pedido.onsuccess = () => {
                    const transacao = pedido.result.transaction('eventos', 'readwrite');
                    transacao.objectStore('eventos').put(evento);
                    transacao.oncomplete = () => resolver();
                    transacao.onerror = () => rejeitar(transacao.error);
                };
                pedido.onerror = () => rejeitar(pedido.error);
            }),
        evento,
    );

const lerEvento = (page: Page, id: string) =>
    page.evaluate(
        (id) =>
            new Promise<Evento>((resolver, rejeitar) => {
                const pedido = indexedDB.open('lancheiro', 1);
                pedido.onsuccess = () => {
                    const leitura = pedido.result.transaction('eventos').objectStore('eventos').get(id);
                    leitura.onsuccess = () => resolver(leitura.result as Evento);
                    leitura.onerror = () => rejeitar(leitura.error);
                };
                pedido.onerror = () => rejeitar(pedido.error);
            }),
        id,
    );

test('o PDV envia a fila local e guarda o estado que o servidor devolve, mesmo no reenvio', async ({ page }) => {
    await entrar(page, USUARIOS.vendedorZe);
    await page.goto('/pdv');
    const trilho = page.getByRole('banner', { name: 'Trilho' });

    const evento = {
        id: await page.evaluate(() => crypto.randomUUID()),
        loja: await lojaAtiva(page),
        tipo: 'tipo_de_teste',
        aparelho: 'caixa-e2e',
        sequencia: 1,
        estado: 'pendente',
        criado_em: new Date().toISOString(),
        dados: { numero: 'A-0001' },
    };
    await gravarPendente(page, evento);

    await expect(trilho).toContainText('1 venda a sincronizar');
    await expect.poll(async () => (await lerEvento(page, evento.id)).estado, { timeout: 15_000 }).not.toBe('pendente');
    await expect(trilho).toContainText('0 vendas a sincronizar');
    expect(await lerEvento(page, evento.id)).toMatchObject({
        estado: 'rejeitado',
        motivo: 'Tipo de evento desconhecido: tipo_de_teste',
    });

    // Reenvio do mesmo UUID com outro tipo: o servidor devolve o resultado anterior.
    await gravarPendente(page, { ...evento, tipo: 'outro_tipo' });
    await expect.poll(async () => (await lerEvento(page, evento.id)).estado, { timeout: 15_000 }).not.toBe('pendente');
    expect((await lerEvento(page, evento.id)).motivo).toBe('Tipo de evento desconhecido: tipo_de_teste');
});

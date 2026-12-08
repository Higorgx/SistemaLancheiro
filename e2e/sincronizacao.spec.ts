import { expect, test, type Page } from '@playwright/test';

import { USUARIOS, entrar, gravarPendente, sessaoDaPagina } from './ajuda';

interface Evento {
    id: string;
    estado: string;
    motivo?: string | null;
}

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

    const evento = await gravarPendente(page, {
        tipo: 'tipo_de_teste',
        aparelho: 'caixa-e2e',
        dados: { numero: 'A-0001' },
    });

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

test('evento de outra loja ou de outra pessoa fica guardado no aparelho: não conta nem sobe nesta sessão', async ({
    page,
}) => {
    await entrar(page, USUARIOS.vendedorZe);
    await page.goto('/pdv');
    const trilho = page.getByRole('banner', { name: 'Trilho' });
    const { loja, usuario } = await sessaoDaPagina(page);

    const deOutraLoja = await gravarPendente(page, { loja: loja + 1000, tipo: 'tipo_de_teste' });
    const deOutraPessoa = await gravarPendente(page, { usuario: usuario + 1000, tipo: 'tipo_de_teste' });
    const desta = await gravarPendente(page, { tipo: 'tipo_de_teste' });

    await expect.poll(async () => (await lerEvento(page, desta.id)).estado, { timeout: 15_000 }).not.toBe('pendente');
    await expect(trilho).toContainText('0 vendas a sincronizar');
    expect((await lerEvento(page, deOutraLoja.id)).estado).toBe('pendente');
    expect((await lerEvento(page, deOutraPessoa.id)).estado).toBe('pendente');
});

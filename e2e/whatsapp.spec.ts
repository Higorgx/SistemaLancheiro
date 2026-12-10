// H74, H97 e H98: modos de WhatsApp, conexão por QR Code com aviso aceito e resposta automática.
// O serviço de WhatsApp (servicos/whatsapp) não roda nos testes de navegador: para chegar ao modo
// QR Code, o teste sobe no lugar dele um serviço falso, só com as respostas que o backend lê, e o
// derruba para ver a loja desligar com o serviço fora do ar. Loja própria (C-011).

import { createHash } from 'node:crypto';
import { createServer, type Server } from 'node:http';

import { expect, test, type Page } from './base';

import { abrirCaixa, lojaPropria, receberEmDinheiro } from './ajuda';

/** Endereço padrão do serviço (`WHATSAPP_SERVICO_URL` em src/config/services.rs). */
const PORTA_DO_SERVICO = 3456;

async function ligarModuloWhatsApp(page: Page) {
    await page.goto('/configuracoes');
    await page.getByLabel('WhatsApp').check();
    await page.getByRole('button', { name: 'Salvar configurações' }).click();
    await expect(page.getByRole('region', { name: /^Avisos/ })).toContainText('Configurações salvas.');
}

/** Serviço falso: abre a sessão e responde o estado (de início, um QR Code esperando leitura). */
async function servicoFalso(): Promise<{ servico: Server; mudarEstado: (estado: string) => void }> {
    let estado = 'qrcode';
    const servico = createServer((pedido, resposta) => {
        resposta.setHeader('content-type', 'application/json');
        resposta.end(pedido.method === 'DELETE' ? '{}' : JSON.stringify({ estado, qr: '2@teste-lancheiro' }));
    });
    await new Promise<void>((pronto) => servico.listen(PORTA_DO_SERVICO, '127.0.0.1', pronto));
    return { servico, mudarEstado: (novo) => (estado = novo) };
}

async function derrubar(servico: Server) {
    servico.closeAllConnections();
    await new Promise((fechado) => servico.close(fechado));
}

test('H74 e H98: modos de WhatsApp com mensagem pronta e resposta automática configurável', async ({ page }) => {
    await lojaPropria(page);
    await page.goto('/whatsapp');
    await expect(page.getByText('O módulo WhatsApp está desligado na configuração da loja.')).toBeVisible();
    await ligarModuloWhatsApp(page);

    await page.goto('/whatsapp');
    await expect(page.getByText('O módulo WhatsApp está desligado')).toHaveCount(0);
    await expect(page.getByLabel(/^Desligado/)).toBeChecked();
    await expect(page.getByRole('region', { name: 'Mensagem pronta' })).toHaveCount(0);

    await page.getByLabel(/^Link do cardápio/).click();
    await expect(page.getByLabel(/^Link do cardápio/)).toBeChecked();
    await expect(page.getByRole('region', { name: 'Mensagem pronta' })).toContainText(
        /Faça seu pedido pelo nosso cardápio: http.*\/cardapio\/.*\?origem=whatsapp/,
    );
    await expect(page.getByRole('region', { name: 'Resposta automática' })).toHaveCount(0);

    await page.getByLabel(/^API oficial/).click();
    await expect(page.getByRole('region', { name: 'Integração' })).toContainText(/\/webhooks\/whatsapp\//);
    const resposta = page.getByRole('region', { name: 'Resposta automática' });
    await resposta.getByLabel('Responder sozinho com o link do cardápio').check();
    await resposta.getByLabel('Texto antes do link').fill('Oi! Peça pelo cardápio:');
    await resposta.getByRole('button', { name: 'Salvar resposta automática' }).click();

    await page.reload();
    await expect(resposta.getByLabel('Responder sozinho com o link do cardápio')).toBeChecked();
    await expect(resposta.getByLabel('Texto antes do link')).toHaveValue('Oi! Peça pelo cardápio:');

    await page.goto('/whatsapp/mensagens');
    await expect(page.getByRole('heading', { level: 1, name: 'Mensagens do WhatsApp' })).toBeVisible();
    await expect(page.getByText('Nenhuma mensagem ainda.')).toBeVisible();
});

test('H97: conectar por QR Code exige o aceite do aviso; trilho mostra o estado; desconecta com o serviço fora', async ({
    page,
}) => {
    await lojaPropria(page);
    await ligarModuloWhatsApp(page);
    await page.goto('/whatsapp');
    const conexao = page.getByRole('region', { name: 'Conexão por QR Code' });
    const conectar = conexao.getByRole('button', { name: 'Conectar por QR Code' });
    await expect(conexao).toContainText('A conexão por QR Code não é oficial');
    await expect(conectar).toBeDisabled();
    await conexao.getByLabel('Li o aviso e quero conectar mesmo assim').check();
    await expect(conectar).toBeEnabled();

    // Sem o serviço, não conecta e diz por quê.
    await conectar.click();
    await expect(conexao).toContainText('O serviço de WhatsApp não respondeu. Tente de novo em instantes.');

    const { servico, mudarEstado } = await servicoFalso();
    try {
        await conectar.click();
        await expect(conexao).toContainText('Estado: Esperando a leitura do QR Code');
        await expect(conexao.getByRole('img', { name: 'QR Code para conectar o WhatsApp' })).toBeVisible();

        await page.goto('/caixa');
        await expect(page.getByRole('banner', { name: 'Trilho' })).toContainText('WhatsApp esperando o QR Code');

        // A sessão cai: a configuração lê o estado novo do serviço, e o trilho acompanha.
        mudarEstado('reconectando');
        await page.goto('/whatsapp');
        await page.goto('/caixa');
        await expect(page.getByRole('banner', { name: 'Trilho' })).toContainText('WhatsApp reconectando');
    } finally {
        await derrubar(servico);
    }

    // Com o serviço fora do ar, a tela avisa e a loja desconecta do mesmo jeito.
    await page.goto('/whatsapp');
    await expect(conexao).toContainText('O serviço de WhatsApp não respondeu. Os pedidos seguem normalmente');
    await conexao.getByRole('button', { name: 'Desconectar' }).click();
    await expect(conectar).toBeVisible();
    await expect(page.getByLabel(/^Desligado/)).toBeChecked();

    await page.goto('/caixa');
    await expect(page.getByRole('banner', { name: 'Trilho' })).not.toContainText('WhatsApp');
});

test('H105: mensagens agrupadas por número; número sem cadastro vira cliente com o nome do perfil', async ({
    page,
}) => {
    await lojaPropria(page);
    await ligarModuloWhatsApp(page);
    await page.goto('/whatsapp');
    await page.getByLabel(/^API oficial/).click();
    const integracao = page.getByRole('region', { name: 'Integração' });
    await expect(integracao).toContainText(/\/webhooks\/whatsapp\//);
    const [webhook, segredo] = await integracao.locator('code').allTextContents();

    // Mensagens assinadas como o provedor da API oficial (WhatsAppFalso::assinar).
    const receber = async (id: string, telefone: string, texto: string, nome?: string) => {
        const corpo = JSON.stringify({ tipo: 'mensagem', id, telefone, texto, nome });
        const assinatura = createHash('sha256')
            .update(
                Buffer.concat([Buffer.from('whatsapp\0'), Buffer.from(segredo), Buffer.from([0]), Buffer.from(corpo)]),
            )
            .digest('hex');
        const resposta = await page.request.post(new URL(webhook).pathname, {
            data: corpo,
            headers: { 'content-type': 'application/json', 'x-lancheiro-assinatura': assinatura },
        });
        expect(resposta.status()).toBe(200);
    };
    await receber('E1', '5511912345678', 'Vocês entregam?');
    await receber('E2', '5551987654321', 'Oi, tem X-Salada?', 'Ana Paula');
    await receber('E3', '5551987654321', 'Quero dois', 'Ana Paula');

    await page.goto('/whatsapp/mensagens');
    const conversas = page.getByRole('navigation', { name: 'Conversas' });
    await expect(conversas.getByRole('link')).toHaveCount(2);
    const ana = conversas.getByRole('link', { name: /^Ana Paula/ });
    await expect(ana).toContainText('2 mensagens');
    await expect(ana).toContainText('Sem cadastro');

    await ana.click();
    const conversa = page.getByRole('region', { name: 'Conversa com Ana Paula' });
    await expect(conversa.getByRole('list', { name: 'Mensagens' }).getByRole('listitem')).toHaveCount(2);
    await expect(conversa).toContainText('(51) 98765-4321');
    const salvar = conversa.getByRole('form', { name: 'Salvar cliente' });
    await expect(salvar.getByLabel('Nome do cliente')).toHaveValue('Ana Paula');
    await salvar.getByRole('button', { name: 'Salvar cliente' }).click();

    await expect(page.getByRole('region', { name: /^Avisos/ })).toContainText('Cliente Ana Paula cadastrado.');
    await expect(conversa.getByRole('link', { name: 'Ana Paula' })).toBeVisible();
    await expect(conversa.getByRole('form', { name: 'Salvar cliente' })).toHaveCount(0);
    await expect(conversas.getByRole('link', { name: /^Ana Paula/ })).not.toContainText('Sem cadastro');
});

test('H119: pedido pendente do WhatsApp abre no PDV para conferir e sai da lista quando vira venda', async ({
    page,
}) => {
    await lojaPropria(page);
    await ligarModuloWhatsApp(page);
    await page.goto('/whatsapp');
    await page.getByLabel(/^API oficial/).click();
    const integracao = page.getByRole('region', { name: 'Integração' });
    await expect(integracao).toContainText(/\/webhooks\/whatsapp\//);
    const [webhook, segredo] = await integracao.locator('code').allTextContents();

    // Um item do catálogo e um que não existe: o pedido não vira venda sozinho e fica pendente.
    const catalogo = (await (await page.request.get('/sync/catalogo')).json()) as {
        produtos: { id: number; nome: string }[];
    };
    const refri = catalogo.produtos.find((produto) => produto.nome === 'Refrigerante lata')!.id;
    const corpo = JSON.stringify({
        id: 'P1',
        telefone: '5551987654321',
        itens: [
            { produto_id: refri, quantidade: 2 },
            { produto_id: 999999, quantidade: 1 },
        ],
    });
    const assinatura = createHash('sha256')
        .update(Buffer.concat([Buffer.from('whatsapp\0'), Buffer.from(segredo), Buffer.from([0]), Buffer.from(corpo)]))
        .digest('hex');
    const resposta = await page.request.post(new URL(webhook).pathname, {
        data: corpo,
        headers: { 'content-type': 'application/json', 'x-lancheiro-assinatura': assinatura },
    });
    expect(resposta.status()).toBe(202);

    await abrirCaixa(page);
    await page.goto('/whatsapp');
    const pendentes = page.getByRole('region', { name: 'Pedidos pendentes' });
    await pendentes.getByRole('link', { name: 'Lançar no PDV' }).click();
    await expect(page).toHaveURL(/\/pdv\?whatsapp=\d+$/);
    const pedido = page.getByRole('region', { name: 'Pedido em aberto' });
    await expect(pedido).toContainText('Pedido do WhatsApp de (51) 98765-4321: confira os itens antes de receber.');
    await expect(pedido).toContainText('1× produto 999999: fora do catálogo ou indisponível.');
    await expect(pedido.getByRole('listitem').filter({ hasText: 'Refrigerante lata' })).toContainText('2');
    await expect(page.getByLabel('Pedido do WhatsApp')).toBeChecked();
    await receberEmDinheiro(page, 'R$ 14,00');
    await expect(page.getByText(/^Pedido .* recebido\./)).toBeVisible();
    await expect(
        page.getByRole('banner', { name: 'Trilho' }).getByText('0 vendas a sincronizar', { exact: true }),
    ).toBeVisible({ timeout: 15_000 });

    await page.goto('/whatsapp');
    await expect(pendentes.getByText('Nenhum pedido pendente.')).toBeVisible();
});

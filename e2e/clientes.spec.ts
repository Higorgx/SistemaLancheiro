// H47: cadastro de cliente com telefone e CPF/CNPJ validados (RF-25 CA1, CA2). Loja própria (C-011).

import { expect, test } from './base';

import { abrirCaixa, lojaPropria, receberEmDinheiro } from './ajuda';

// Cada teste tem a própria loja (e o próprio servidor, quando desliga): rodam em paralelo.
test.describe.configure({ mode: 'parallel' });

test('H47: cadastra cliente com máscara e mostra o erro no campo inválido', async ({ page }) => {
    await lojaPropria(page);
    await page.goto('/clientes');
    await expect(page.getByText('Nenhum cliente ainda.')).toBeVisible();

    const novo = page.getByRole('region', { name: 'Novo cliente' });
    await novo.getByLabel('Nome').fill('Ana Paula');
    await novo.getByLabel('Telefone').fill('11 8765-432');
    await novo.getByLabel('CPF ou CNPJ').fill('529.982.247-24');
    await novo.getByRole('button', { name: 'Cadastrar cliente' }).click();
    await expect(novo.getByText('Telefone inválido: use o DDD e o número, como (11) 98765-4321.')).toBeVisible();
    await expect(novo.getByLabel('Telefone')).toBeFocused();
    await expect(novo.getByLabel('Telefone')).toHaveAttribute('aria-invalid', 'true');

    await novo.getByLabel('Telefone').fill('(11) 98765-4321');
    await novo.getByRole('button', { name: 'Cadastrar cliente' }).click();
    await expect(novo.getByText('CPF ou CNPJ inválido: confira os números.')).toBeVisible();
    await expect(novo.getByLabel('CPF ou CNPJ')).toBeFocused();

    await novo.getByLabel('CPF ou CNPJ').fill('529.982.247-25');
    await novo.getByRole('button', { name: 'Cadastrar cliente' }).click();
    const lista = page.getByRole('region', { name: 'Clientes da loja' });
    const linha = lista.getByRole('listitem').filter({ hasText: 'Ana Paula' });
    await expect(linha).toContainText('(11) 98765-4321');
    await expect(linha).toContainText('CPF 529.982.247-25');
    await expect(novo.getByLabel('Nome')).toHaveValue('');
});

test('H48: o cliente ganha mais de um endereço; campo obrigatório vazio não envia', async ({ page }) => {
    await lojaPropria(page);
    await page.goto('/clientes');
    const novo = page.getByRole('region', { name: 'Novo cliente' });
    await novo.getByLabel('Nome').fill('Bruno Souza');
    await novo.getByLabel('Telefone').fill('(51) 98765-4321');
    await novo.getByRole('button', { name: 'Cadastrar cliente' }).click();
    await page.getByRole('region', { name: 'Clientes da loja' }).getByRole('link', { name: 'Bruno Souza' }).click();

    await expect(page.getByRole('heading', { level: 1, name: 'Bruno Souza' })).toBeVisible();
    await expect(page.getByText('Nenhum endereço ainda.')).toBeVisible();
    const endereco = page.getByRole('region', { name: 'Novo endereço' });
    await endereco.getByLabel('Rua ou avenida').fill('Rua das Flores');
    await endereco.getByLabel('Número').fill('120');
    await endereco.getByLabel('Cidade').fill('Porto Alegre');
    await endereco.getByRole('button', { name: 'Adicionar endereço' }).click();
    // Campo obrigatório vazio: o navegador segura o envio e leva o foco a ele (a mensagem do servidor
    // está em tests/integracao/enderecos_de_cliente.rs).
    await expect(endereco.getByLabel('Bairro')).toBeFocused();
    expect(await endereco.getByLabel('Bairro').evaluate((campo: HTMLInputElement) => campo.validity.valueMissing)).toBe(
        true,
    );
    await expect(page.getByText('Nenhum endereço ainda.')).toBeVisible();

    await endereco.getByLabel('Bairro').fill('Centro');
    await endereco.getByLabel('Referência').fill('Portão azul');
    await endereco.getByRole('button', { name: 'Adicionar endereço' }).click();
    await expect(page.getByText('Endereço adicionado.', { exact: true })).toBeVisible();
    await endereco.getByLabel('Rua ou avenida').fill('Av. Ipiranga');
    await endereco.getByLabel('Número').fill('s/n');
    await endereco.getByLabel('Bairro').fill('Azenha');
    await endereco.getByLabel('Cidade').fill('Porto Alegre');
    await endereco.getByRole('button', { name: 'Adicionar endereço' }).click();

    const lista = page.getByRole('region', { name: 'Endereços' }).getByRole('listitem');
    await expect(lista).toHaveCount(2);
    await expect(lista.nth(0)).toContainText('Rua das Flores, 120');
    await expect(lista.nth(0)).toContainText('Referência: Portão azul');
    await expect(lista.nth(1)).toContainText('Av. Ipiranga, s/n');
    await expect(lista.nth(1)).toContainText('Azenha, Porto Alegre');
});

test('H49: a venda leva o cliente escolhido no PDV e aparece no histórico dele', async ({ page }) => {
    await lojaPropria(page);
    await page.goto('/clientes');
    const novo = page.getByRole('region', { name: 'Novo cliente' });
    await novo.getByLabel('Nome').fill('Carla Dias');
    await novo.getByLabel('Telefone').fill('(51) 98765-4321');
    await novo.getByRole('button', { name: 'Cadastrar cliente' }).click();
    await expect(page.getByRole('link', { name: 'Carla Dias' })).toBeVisible();

    await abrirCaixa(page);
    await page.goto('/pdv');
    await page
        .getByRole('list', { name: 'Produtos' })
        .getByRole('button', { name: /^Refrigerante lata/ })
        .click();
    await page.getByLabel('Cliente', { exact: true }).selectOption({ label: 'Carla Dias, (51) 98765-4321' });
    await receberEmDinheiro(page, 'R$ 7,00');
    await expect(page.getByText(/^Pedido .* recebido\./)).toBeVisible();
    await expect(page.getByLabel('Cliente', { exact: true })).toHaveValue('');
    await expect(page.getByRole('banner', { name: 'Trilho' })).toContainText('0 vendas a sincronizar');

    await page.goto('/clientes');
    await page.getByRole('link', { name: 'Carla Dias' }).click();
    const compras = page.getByRole('region', { name: 'Compras' }).getByRole('listitem');
    await expect(compras).toHaveCount(1);
    await expect(compras.first()).toContainText('R$ 7,00');
    await expect(page.getByRole('main')).not.toContainText(/fiado|saldo/i);
});

test('H50: o proprietário exporta os dados do cliente e depois os exclui', async ({ page }) => {
    await lojaPropria(page);
    await page.goto('/clientes');
    const novo = page.getByRole('region', { name: 'Novo cliente' });
    await novo.getByLabel('Nome').fill('Diego Lima');
    await novo.getByLabel('Telefone').fill('(51) 98765-4321');
    await novo.getByRole('button', { name: 'Cadastrar cliente' }).click();
    await page.getByRole('region', { name: 'Clientes da loja' }).getByRole('link', { name: 'Diego Lima' }).click();
    await expect(page.getByRole('heading', { level: 1, name: 'Diego Lima' })).toBeVisible();

    const baixando = page.waitForEvent('download');
    await page.getByRole('link', { name: 'Exportar dados' }).click();
    const arquivo = await baixando;
    expect(arquivo.suggestedFilename()).toMatch(/^cliente-\d+\.json$/);
    const caminho = await arquivo.path();
    const dados = JSON.parse(await import('node:fs/promises').then((fs) => fs.readFile(caminho, 'utf8')));
    expect(dados.cliente.nome).toBe('Diego Lima');
    expect(dados.cliente.telefone).toBe('51987654321');

    await page.getByRole('button', { name: 'Excluir dados' }).click();
    const confirmacao = page.getByRole('alertdialog', { name: 'Excluir os dados de Diego Lima?' });
    await confirmacao.getByRole('button', { name: 'Manter dados' }).click();
    await expect(page.getByRole('heading', { level: 1, name: 'Diego Lima' })).toBeVisible();
    await page.getByRole('button', { name: 'Excluir dados' }).click();
    await confirmacao.getByRole('button', { name: 'Excluir dados' }).click();
    await expect(
        page.getByText('Dados do cliente excluídos. As vendas continuam, sem os dados pessoais.', { exact: true }),
    ).toBeVisible();
    await expect(page.getByText('Nenhum cliente ainda.')).toBeVisible();
});

test('H106 e H107: busca de cliente e de venda; da ficha do cliente para a venda nova e para a venda feita', async ({
    page,
}) => {
    await lojaPropria(page);
    await page.goto('/clientes');
    const novo = page.getByRole('region', { name: 'Novo cliente' });
    for (const [nome, fone] of [
        ['Carla Dias', '(51) 98765-4321'],
        ['Bruno Sá', '(11) 91234-5678'],
    ]) {
        await novo.getByLabel('Nome').fill(nome);
        await novo.getByLabel('Telefone').fill(fone);
        await novo.getByRole('button', { name: 'Cadastrar cliente' }).click();
        await expect(page.getByRole('link', { name: nome })).toBeVisible();
    }

    // H106 CA2: a busca acha pelo nome sem acento e por parte do telefone.
    const lista = page.getByRole('list', { name: 'Clientes' });
    await page.getByLabel('Buscar cliente').fill('bruno sa');
    await expect(lista.getByRole('link')).toHaveText(['Bruno Sá']);
    await page.getByLabel('Buscar cliente').fill('8765');
    await expect(lista.getByRole('link')).toHaveText(['Carla Dias']);

    // H107 CA2: "Nova venda" abre o PDV com o cliente escolhido.
    await abrirCaixa(page);
    await page.goto('/clientes');
    await page.getByRole('link', { name: 'Carla Dias' }).click();
    await page.getByRole('link', { name: 'Nova venda' }).click();
    await expect(page.getByLabel('Cliente', { exact: true })).toHaveValue(/^\d+$/);
    await expect(page.getByLabel('Cliente', { exact: true }).locator('option:checked')).toHaveText(
        'Carla Dias, (51) 98765-4321',
    );
    await page
        .getByRole('list', { name: 'Produtos' })
        .getByRole('button', { name: /^Refrigerante lata/ })
        .click();
    await receberEmDinheiro(page, 'R$ 7,00');
    await expect(page.getByText(/^Pedido .* recebido\./)).toBeVisible();
    await expect(page.getByRole('banner', { name: 'Trilho' })).toContainText('0 vendas a sincronizar');

    // H107 CA1: o pedido na ficha leva à venda, que mostra o cliente e o canal.
    await page.goto('/clientes');
    await page.getByRole('link', { name: 'Carla Dias' }).click();
    await page
        .getByRole('region', { name: 'Compras' })
        .getByRole('link', { name: /^Pedido / })
        .click();
    await expect(page.getByRole('region', { name: /^Venda / })).toContainText('Balcão');
    await expect(page.getByRole('region', { name: /^Venda / }).getByRole('link', { name: 'Carla Dias' })).toBeVisible();

    // H106 CA1: a lista de vendas busca pelo cliente.
    const busca = page.getByRole('search', { name: 'Buscar vendas' });
    await busca.getByLabel('Número, cliente ou telefone').fill('bruno');
    await busca.getByRole('button', { name: 'Buscar' }).click();
    await expect(page.getByText('Nenhuma venda encontrada.')).toBeVisible();
    await busca.getByLabel('Número, cliente ou telefone').fill('carla');
    await busca.getByRole('button', { name: 'Buscar' }).click();
    await expect(page.getByRole('region', { name: 'Últimas vendas' }).getByRole('listitem')).toHaveCount(1);
});

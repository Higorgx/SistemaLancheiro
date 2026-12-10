// H84 a H90: contas com baixa parcial e cancelamento, despesas no fluxo de caixa, relatórios de
// vendas e de caixa por período, liberação de CMV e margem e exportação em CSV. Loja própria
// (C-011). O fuso do navegador é o da loja: o servidor conta os dias em America/Sao_Paulo.

import { readFile } from 'node:fs/promises';

import { expect, test, type Page } from './base';

import { abrirCaixa, lojaPropria, receberEmDinheiro } from './ajuda';

// Cada teste tem a própria loja (e o próprio servidor, quando desliga): rodam em paralelo.
test.describe.configure({ mode: 'parallel' });

test.use({ timezoneId: 'America/Sao_Paulo' });

const avisos = (page: Page) => page.getByRole('region', { name: /^Avisos/ });

/** Hoje na loja, no formato do campo de data. */
const hoje = () => new Date().toLocaleDateString('sv-SE', { timeZone: 'America/Sao_Paulo' });

async function lancarConta(page: Page, conta: { tipo: string; origem: string; valor: string; parcelas: string }) {
    await page.goto('/contas');
    const nova = page.getByRole('region', { name: 'Nova conta' });
    await nova.getByLabel(conta.tipo).check();
    await nova.getByLabel('Origem').fill(conta.origem);
    await nova.getByLabel('Valor total (R$)').fill(conta.valor);
    await nova.getByLabel('Vencimento').fill(hoje());
    await nova.getByLabel('Parcelas').fill(conta.parcelas);
    await nova.getByRole('button', { name: 'Lançar conta' }).click();
}

/** Filtra o relatório pelo período e confere a rota. */
async function verPeriodo(page: Page, de: string, ate: string) {
    await page.getByLabel('De', { exact: true }).fill(de);
    await page.getByLabel('Até', { exact: true }).fill(ate);
    await page.getByRole('button', { name: 'Ver período' }).click();
    await expect(page).toHaveURL(new RegExp(`de=${de}&ate=${ate}`));
}

test('H84 e H85: conta parcelada com baixa parcial, baixa acima do saldo recusada e cancelamento com histórico', async ({
    page,
}) => {
    await lojaPropria(page);
    await lancarConta(page, { tipo: 'A pagar', origem: 'Aluguel', valor: '300,00', parcelas: '3' });
    await expect(avisos(page)).toContainText('3 parcelas lançadas.');
    const contas = page.getByRole('list', { name: 'Contas por vencimento' });
    await expect(contas.getByRole('listitem').filter({ hasText: 'Aluguel' })).toHaveCount(3);
    const primeira = contas.getByRole('listitem').filter({ hasText: 'parcela 1 de 3' });
    const segunda = contas.getByRole('listitem').filter({ hasText: 'parcela 2 de 3' });
    await expect(primeira).toContainText('A pagar, parcela 1 de 3, aberta');

    await primeira.getByText('Dar baixa em Aluguel (parcela 1 de 3)').click();
    await primeira.getByLabel('Valor (R$)').fill('40,00');
    await primeira.getByRole('button', { name: 'Registrar baixa' }).click();
    await expect(avisos(page)).toContainText('Baixa registrada. Restam R$ 60,00.');
    await expect(primeira).toContainText('paga em parte');
    await expect(primeira).toContainText('Pago R$ 40,00; saldo R$ 60,00.');

    await segunda.getByText('Dar baixa em Aluguel (parcela 2 de 3)').click();
    await segunda.getByLabel('Valor (R$)').fill('150,00');
    await segunda.getByRole('button', { name: 'Registrar baixa' }).click();
    await expect(segunda).toContainText('A baixa passa do saldo da conta: restam R$ 100,00.');
    await expect(segunda).toContainText('A pagar, parcela 2 de 3, aberta');

    await primeira.getByText('Cancelar Aluguel (parcela 1 de 3)').click();
    await primeira.getByLabel('Motivo').fill('Contrato encerrado');
    await primeira.getByRole('button', { name: 'Cancelar conta' }).click();
    await expect(avisos(page)).toContainText('Conta cancelada. As baixas feitas continuam no histórico.');
    await expect(primeira).toContainText('A pagar, parcela 1 de 3, cancelada');
    const historico = primeira.getByRole('list', { name: 'Histórico de Aluguel (parcela 1 de 3)' });
    await expect(historico).toContainText('Baixa de R$ 40,00');
    await expect(historico).toContainText('restou R$ 60,00.');
    await expect(historico).toContainText('Cancelada: Contrato encerrado');
    await expect(primeira.getByText('Dar baixa em Aluguel (parcela 1 de 3)')).toHaveCount(0);
});

test('H86: despesa e conta recebida entram no fluxo de caixa do período', async ({ page }) => {
    await lojaPropria(page);
    await lancarConta(page, { tipo: 'A receber', origem: 'Festa da escola', valor: '50,00', parcelas: '1' });
    const conta = page.getByRole('list', { name: 'Contas por vencimento' }).getByRole('listitem').first();
    await conta.getByText('Dar baixa em Festa da escola').click();
    await conta.getByLabel('Valor (R$)').fill('50,00');
    await conta.getByRole('button', { name: 'Registrar baixa' }).click();
    await expect(avisos(page)).toContainText('Baixa registrada. Conta quitada.');

    await page.goto('/fluxo-de-caixa');
    await page.getByLabel('Categoria').fill('Gás');
    await page.getByLabel('Descrição (opcional)').fill('Botijão');
    await page.getByLabel('Valor (R$)').fill('45,50');
    await expect(page.getByLabel('Data')).toHaveValue(hoje());
    await page.getByRole('button', { name: 'Lançar despesa' }).click();
    await expect(avisos(page)).toContainText('Despesa lançada.');
    await expect(page.getByRole('list', { name: 'Despesas' })).toContainText(/Gás · Botijão\s*R\$ 45,50/);

    const linha = page
        .getByRole('table', { name: 'Movimento por dia' })
        .getByRole('row', { name: hoje().split('-').reverse().join('/') });
    await expect(linha.getByRole('cell')).toHaveText(['R$ 0,00', 'R$ 50,00', 'R$ 0,00', 'R$ 45,50', 'R$ 4,50']);
    await expect(page.getByText('Entradas').locator('..')).toContainText('R$ 50,00');
    await expect(page.getByText('Saídas').locator('..')).toContainText('R$ 45,50');
    await expect(page.getByText('Saldo', { exact: true }).locator('..')).toContainText('R$ 4,50');

    await verPeriodo(page, '2020-01-01', '2020-01-31');
    await expect(page.getByText('Nenhum movimento no período.')).toBeVisible();
    await expect(page.getByText('Nenhuma despesa no período.')).toBeVisible();
});

test('H87 e H88: venda e fechamento de caixa nos relatórios do período', async ({ page }) => {
    await lojaPropria(page);
    await abrirCaixa(page);
    await page.goto('/pdv');
    await page
        .getByRole('list', { name: 'Produtos' })
        .getByRole('button', { name: /^Refrigerante lata/ })
        .click();
    await receberEmDinheiro(page, 'R$ 7,00');
    await expect(page.getByText(/^Pedido .* recebido\./)).toBeVisible();
    await expect(
        page.getByRole('banner', { name: 'Trilho' }).getByText('0 vendas a sincronizar', { exact: true }),
    ).toBeVisible({ timeout: 30_000 });

    await page.goto('/caixa');
    const fechar = page.getByRole('form', { name: 'Fechar caixa' });
    await expect(fechar).toContainText('Registrado: R$ 7,00');
    await fechar.getByLabel('Dinheiro na gaveta (R$)').fill('7,00');
    await fechar.getByLabel('Comprovantes de cartão (R$)').fill('0');
    await fechar.getByRole('button', { name: 'Fechar caixa' }).click();
    await page.getByRole('alertdialog').getByRole('button', { name: 'Fechar o caixa' }).click();
    await expect(avisos(page)).toContainText('Caixa fechado, sem diferença.');

    await page.goto('/relatorios/vendas');
    await expect(page.getByRole('heading', { level: 1, name: 'Vendas por canal' })).toBeVisible();
    await expect(
        page
            .getByRole('region', { name: 'Por canal' })
            .getByRole('row', { name: /^Balcão/ })
            .getByRole('cell'),
    ).toHaveText(['1', 'R$ 7,00', '0 (R$ 0,00)', '0 (R$ 0,00)', 'R$ 0,00']);
    await expect(page.getByRole('row', { name: /^Dinheiro/ }).getByRole('cell')).toHaveText(['1', 'R$ 7,00']);
    await verPeriodo(page, '2020-01-01', '2020-01-31');
    await expect(page.getByText('Nenhuma venda no período.')).toBeVisible();
    await expect(page.getByText('Nenhum pagamento no período.')).toBeVisible();

    await page.goto('/relatorios/caixa');
    const fechamento = page.getByRole('list', { name: 'Fechamentos' }).getByRole('listitem');
    await expect(fechamento).toHaveCount(1);
    await expect(fechamento.getByRole('row', { name: /^Dinheiro/ }).getByRole('cell')).toHaveText([
        'R$ 7,00',
        'R$ 7,00',
        'Sem diferença',
    ]);
    await verPeriodo(page, '2020-01-01', '2020-01-31');
    await expect(page.getByText('Nenhum caixa fechado no período.')).toBeVisible();
});

test('H89: o Proprietário vê CMV e margem e libera para o Gerente', async ({ page }) => {
    await lojaPropria(page);
    await page.goto('/relatorios/vendas');
    const margem = page.getByRole('region', { name: 'CMV e margem' });
    await expect(margem).toContainText('Receita');
    await expect(margem).toContainText('CMV');
    const liberar = margem.getByLabel('O Gerente também vê CMV e margem');
    await expect(liberar).not.toBeChecked();
    await liberar.click();
    await expect(liberar).toBeChecked();
    await page.reload();
    await expect(liberar).toBeChecked();
    await liberar.click();
    await expect(liberar).not.toBeChecked();
    await page.reload();
    await expect(liberar).not.toBeChecked();
});

test('H90: exporta as contas do período em CSV para o contador', async ({ page }) => {
    await lojaPropria(page);
    await lancarConta(page, { tipo: 'A pagar', origem: 'Padaria Central', valor: '120,00', parcelas: '1' });
    await expect(avisos(page)).toContainText('Conta lançada.');

    await page.goto('/relatorios/vendas');
    const exportar = page.getByRole('navigation', { name: 'Exportar para o contador' });
    await expect(exportar.getByRole('link')).toHaveText(['Vendas', 'Fechamentos de caixa', 'Contas']);
    const baixando = page.waitForEvent('download');
    await exportar.getByRole('link', { name: 'Contas' }).click();
    const arquivo = await baixando;
    expect(arquivo.suggestedFilename()).toMatch(/^contas-\d{4}-\d{2}-01-a-\d{4}-\d{2}-\d{2}\.csv$/);
    const csv = await readFile(await arquivo.path(), 'utf8');
    const linhas = csv
        .replace(/^\uFEFF/, '')
        .trim()
        .split('\r\n');
    expect(linhas[0]).toBe('conta;tipo;origem;parcela;vencimento;valor;status');
    expect(linhas).toHaveLength(2);
    expect(linhas[1]).toMatch(new RegExp(`^\\d+;pagar;Padaria Central;1/1;${hoje()};120,00;aberta$`));
});

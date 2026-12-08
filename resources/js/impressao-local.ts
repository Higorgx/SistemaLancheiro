// Caminho sem internet da impressão (arquitetura 10, H62): o PDV manda a comanda direto ao agente
// deste computador. O agente escuta só em 127.0.0.1, na porta padrão dele, e confere o segredo e a
// origem da página.

const AGENTE_LOCAL = 'http://127.0.0.1:9123/imprimir';

/** Linhas da comanda da cozinha, no formato do servidor (`vendas::comanda_da_cozinha`). */
export interface ItemDaComanda {
    nome: string;
    quantidade: number;
    inclui: string[];
    escolhas: { nome: string; preco_centavos: number }[];
    observacao: string;
}

export function comandaDaCozinha(numero: string, itens: ItemDaComanda[]): string {
    const linhas = [`COZINHA - Pedido ${numero}`];
    for (const item of itens) {
        linhas.push(`${item.quantidade}x ${item.nome}`);
        if (item.inclui.length > 0) linhas.push(`   Inclui ${item.inclui.join(', ')}`);
        for (const escolha of item.escolhas) {
            linhas.push(`   ${escolha.preco_centavos > 0 ? '+ ' : ''}${escolha.nome}`);
        }
        if (item.observacao.trim()) linhas.push(`   Obs.: ${item.observacao.trim()}`);
    }
    return linhas.join('\n');
}

/** O servidor responde agora? Sem internet ou sem resposta em 1,5 s, não. */
export async function servidorResponde(): Promise<boolean> {
    if (!navigator.onLine) return false;
    try {
        return (await fetch('/up', { cache: 'no-store', signal: AbortSignal.timeout(1500) })).ok;
    } catch {
        return false;
    }
}

/** Manda o documento ao agente local; devolve se ele aceitou. */
export async function imprimirNoAgente(
    segredo: string,
    documento: { id: string; tipo: string; conteudo: string },
): Promise<boolean> {
    try {
        const resposta = await fetch(AGENTE_LOCAL, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', 'X-Lancheiro-Segredo': segredo },
            body: JSON.stringify(documento),
            signal: AbortSignal.timeout(3000),
        });
        return resposta.ok;
    } catch {
        return false;
    }
}

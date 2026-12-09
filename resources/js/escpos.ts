// ESC/POS no navegador, o mesmo do agente (src/impressao/escpos.rs): inicia, escreve as linhas, QR
// nativo e corte. Aqui a página de código é escolhida, para a impressora Bluetooth do aparelho
// imprimir os acentos; "sem acento" é o que o agente faz.

export type PaginaDeCodigo = 'sem_acento' | 'cp850' | 'cp860';

const INICIAR = [0x1b, 0x40];
const AVANCAR_E_CORTAR = [0x1d, 0x56, 0x42, 0x03];
/** Linha que a impressora desenha como QR Code, como no servidor. */
export const QR = '[qr]';

/** `ESC t n` da tabela Epson, seguida pela maioria dos clones: 2 = PC850, 3 = PC860. */
const ESC_T: Record<Exclude<PaginaDeCodigo, 'sem_acento'>, number> = { cp850: 2, cp860: 3 };

const LETRAS = 'áàâãéêíóôõúçÁÀÂÃÉÊÍÓÔÕÚÇ';
const CP850 = [
    0xa0, 0x85, 0x83, 0xc6, 0x82, 0x88, 0xa1, 0xa2, 0x93, 0xe4, 0xa3, 0x87, 0xb5, 0xb7, 0xb6, 0xc7, 0x90, 0xd2, 0xd6,
    0xe0, 0xe2, 0xe5, 0xe9, 0x80,
];
const CP860 = [
    0xa0, 0x85, 0x83, 0x84, 0x82, 0x88, 0xa1, 0xa2, 0x93, 0x94, 0xa3, 0x87, 0x86, 0x91, 0x8f, 0x8e, 0x90, 0x89, 0x8b,
    0x9f, 0x8c, 0x99, 0x96, 0x80,
];

function byteDaLetra(letra: string, pagina: PaginaDeCodigo): number {
    const posicao = LETRAS.indexOf(letra);
    if (posicao >= 0 && pagina !== 'sem_acento') return (pagina === 'cp850' ? CP850 : CP860)[posicao];
    const simples = letra.normalize('NFD').replace(/[\u0300-\u036f]/g, '');
    const codigo = simples.charCodeAt(0);
    return simples.length === 1 && codigo >= 0x20 && codigo < 0x7f ? codigo : 0x3f;
}

function texto(linha: string, pagina: PaginaDeCodigo): number[] {
    return Array.from(linha, (letra) => byteDaLetra(letra, pagina));
}

/** QR Code nativo (`GS ( k`): modelo 2, módulo 6, correção M. */
function qrCode(dados: string): number[] {
    const bytes = texto(dados, 'sem_acento');
    const tamanho = bytes.length + 3;
    const guardar = [0x1d, 0x28, 0x6b, tamanho % 256, Math.floor(tamanho / 256), 0x31, 0x50, 0x30];
    return [
        // modelo 2
        0x1d, 0x28, 0x6b, 0x04, 0x00, 0x31, 0x41, 0x32, 0x00,
        // tamanho do módulo
        0x1d, 0x28, 0x6b, 0x03, 0x00, 0x31, 0x43, 0x06,
        // correção M
        0x1d, 0x28, 0x6b, 0x03, 0x00, 0x31, 0x45, 0x31,
    ].concat(guardar, bytes, [0x1d, 0x28, 0x6b, 0x03, 0x00, 0x31, 0x51, 0x30]);
}

export function renderizar(conteudo: string, pagina: PaginaDeCodigo = 'sem_acento'): Uint8Array {
    const bytes = [...INICIAR];
    if (pagina !== 'sem_acento') bytes.push(0x1b, 0x74, ESC_T[pagina]);
    for (const linha of conteudo.split('\n')) {
        bytes.push(...(linha.startsWith(QR) ? qrCode(linha.slice(QR.length)) : texto(linha, pagina)), 0x0a);
    }
    bytes.push(...AVANCAR_E_CORTAR);
    return new Uint8Array(bytes);
}

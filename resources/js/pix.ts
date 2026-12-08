// BR Code do Pix pela chave, montado no aparelho, sem internet (H101, RF-10, D-23). Mesmo algoritmo de
// `br_code` em src/pix.rs; os dois passam pelos vetores de tests/fixtures/pix.json.

export interface Cobranca {
    chave: string;
    recebedor: string;
    cidade: string;
    valor_centavos: number;
    /** UUID da venda; vai como identificador da transação (campo 62-05). */
    venda: string;
}

// Tamanhos contam caracteres (pontos de código), como `chars().count()` no Rust.
function campo(id: string, valor: string): string {
    return `${id}${String(Array.from(valor).length).padStart(2, '0')}${valor}`;
}

function textoDoPadrao(texto: string, limite: number): string {
    return Array.from(
        texto
            .trim()
            .normalize('NFD')
            .replace(/\p{Diacritic}/gu, ''),
    )
        .slice(0, limite)
        .join('');
}

export function txidDaVenda(venda: string): string {
    return venda.replaceAll('-', '').slice(0, 25);
}

/** CRC16-CCITT (polinômio 0x1021, início 0xFFFF), como pede o BR Code. */
export function crc16(texto: string): string {
    let crc = 0xffff;
    for (const byte of new TextEncoder().encode(texto)) {
        crc ^= byte << 8;
        for (let bit = 0; bit < 8; bit++) crc = crc & 0x8000 ? ((crc << 1) ^ 0x1021) & 0xffff : (crc << 1) & 0xffff;
    }
    return crc.toString(16).toUpperCase().padStart(4, '0');
}

/** Copia e cola do Pix com a chave, o valor exato e o identificador da venda. */
export function brCode(cobranca: Cobranca): string {
    const valor = `${Math.floor(cobranca.valor_centavos / 100)}.${String(cobranca.valor_centavos % 100).padStart(2, '0')}`;
    const semCrc =
        campo('00', '01') +
        campo('01', '12') +
        campo('26', campo('00', 'br.gov.bcb.pix') + campo('01', cobranca.chave)) +
        campo('52', '0000') +
        campo('53', '986') +
        campo('54', valor) +
        campo('58', 'BR') +
        campo('59', textoDoPadrao(cobranca.recebedor, 25)) +
        campo('60', textoDoPadrao(cobranca.cidade, 15)) +
        campo('62', campo('05', txidDaVenda(cobranca.venda))) +
        '6304';
    return semCrc + crc16(semCrc);
}

/** Lê o código campo a campo (subcampos de 26 e 62 como `26.01`) e confere o CRC. */
export function decodificar(codigo: string): Record<string, string> {
    const semCrc = codigo.slice(0, -4);
    if (codigo.length < 8 || !semCrc.endsWith('6304') || crc16(semCrc) !== codigo.slice(-4)) {
        throw new Error('CRC não confere.');
    }
    const campos: Record<string, string> = {};
    const ler = (texto: string, prefixo: string) => {
        let letras = Array.from(texto);
        while (letras.length > 0) {
            const id = letras.slice(0, 2).join('');
            const tamanho = Number(letras.slice(2, 4).join(''));
            if (!/^\d{2}$/.test(id) || !Number.isInteger(tamanho) || letras.length < 4 + tamanho) {
                throw new Error(`Campo ${prefixo}${id} cortado.`);
            }
            const valor = letras.slice(4, 4 + tamanho).join('');
            if (!prefixo && (id === '26' || id === '62')) ler(valor, `${id}.`);
            else campos[prefixo + id] = valor;
            letras = letras.slice(4 + tamanho);
        }
    };
    ler(semCrc.slice(0, -4), '');
    campos['63'] = codigo.slice(-4);
    return campos;
}

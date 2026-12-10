const REAIS = new Intl.NumberFormat('pt-BR', { minimumFractionDigits: 2, maximumFractionDigits: 2 });

/** Valor em centavos para o formato do balcão: 4300 vira "43,00". */
export function dinheiro(centavos: number): string {
    return REAIS.format(centavos / 100);
}

/** Valor em centavos com o símbolo da moeda: 4300 vira "R$ 43,00" (docs/design.md, 14). */
export function reais(centavos: number): string {
    return `R$ ${dinheiro(centavos)}`;
}

const DATA = new Intl.DateTimeFormat('pt-BR', { day: '2-digit', month: '2-digit', year: 'numeric' });
const HORA = new Intl.DateTimeFormat('pt-BR', { hour: '2-digit', minute: '2-digit' });

/** Data no formato brasileiro: "07/12/2026". */
export function data(quando: Date | string): string {
    return DATA.format(new Date(quando));
}

/** Hora no formato brasileiro: "14:05". */
export function hora(quando: Date | string): string {
    return HORA.format(new Date(quando));
}

/** Telefone com DDD: (11) 98765-4321 ou (51) 3333-4444. */
export function telefone(numero: string): string {
    // O WhatsApp manda com o código do país: 55 + DDD + número.
    if (numero.length >= 12 && numero.startsWith('55')) numero = numero.slice(2);
    const meio = numero.length === 11 ? 7 : 6;
    return `(${numero.slice(0, 2)}) ${numero.slice(2, meio)}-${numero.slice(meio)}`;
}

/** CPF ou CNPJ com o rótulo: CPF 529.982.247-25 ou CNPJ 11.222.333/0001-81. */
export function documento(numero: string): string {
    return numero.length === 11
        ? `CPF ${numero.replace(/(\d{3})(\d{3})(\d{3})(\d{2})/, '$1.$2.$3-$4')}`
        : `CNPJ ${numero.replace(/(\d{2})(\d{3})(\d{3})(\d{4})(\d{2})/, '$1.$2.$3/$4-$5')}`;
}

const QUANTIDADE = new Intl.NumberFormat('pt-BR', { maximumFractionDigits: 3 });

/** Quantidade de estoque em milésimos, com a unidade: 2500 em kg vira "2,5 kg". */
export function quantidade(milesimos: number, unidade: string): string {
    return `${QUANTIDADE.format(milesimos / 1000)} ${unidade}`;
}

/** Quantidade em milésimos para um campo de texto: 150 vira "0,15". */
export function quantidadeNoCampo(milesimos: number): string {
    return QUANTIDADE.format(milesimos / 1000).replace(/\./g, '');
}

/** Data sem hora vinda do servidor ("2026-12-10") no formato brasileiro, sem passar por fuso: "10/12/2026". */
export function dia(texto: string): string {
    return texto.split('-').reverse().join('/');
}

/** "25,90", "25.9" ou "25" viram centavos; texto que não é preço vira null (o servidor pede o preço). */
export function centavos(texto: string): number | null {
    const limpo = texto
        .trim()
        .replace(/\s|R\$/g, '')
        .replace(/\.(?=\d{3}(\D|$))/g, '')
        .replace(',', '.');
    if (!/^\d+(\.\d{1,2})?$/.test(limpo)) return null;
    return Math.round(Number(limpo) * 100);
}

export type Mascara = 'telefone' | 'cep' | 'documento';

/** Encaixa os dígitos no molde ("#" é dígito) e para no último dígito, sem separador sobrando no fim. */
function encaixar(digitos: string, molde: string): string {
    let saida = '';
    let usados = 0;
    for (const letra of molde) {
        if (usados === digitos.length) break;
        saida += letra === '#' ? digitos[usados++] : letra;
    }
    return saida;
}

/** Formato do campo enquanto se digita: telefone com DDD, CEP e CPF ou CNPJ. */
export function mascarar(mascara: Mascara, texto: string): string {
    let digitos = texto.replace(/\D/g, '');
    if (mascara === 'telefone') {
        // Colado do WhatsApp, vem com o código do país: 55 + DDD + número.
        if (digitos.length > 11 && digitos.startsWith('55')) digitos = digitos.slice(2);
        digitos = digitos.slice(0, 11);
        return encaixar(digitos, digitos.length === 11 ? '(##) #####-####' : '(##) ####-####');
    }
    if (mascara === 'cep') return encaixar(digitos.slice(0, 8), '#####-###');
    digitos = digitos.slice(0, 14);
    return encaixar(digitos, digitos.length <= 11 ? '###.###.###-##' : '##.###.###/####-##');
}

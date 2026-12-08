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

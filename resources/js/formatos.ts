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

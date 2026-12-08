const REAIS = new Intl.NumberFormat('pt-BR', { minimumFractionDigits: 2, maximumFractionDigits: 2 });

/** Valor em centavos para o formato do balcão: 4300 vira "43,00". */
export function dinheiro(centavos: number): string {
    return REAIS.format(centavos / 100);
}

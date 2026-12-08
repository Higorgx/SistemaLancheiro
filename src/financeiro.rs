//! Financeiro mínimo da loja (RF-20): contas a pagar e a receber.

/// Divide o total em `parcelas` valores inteiros em centavos: a primeira leva o resto da divisão,
/// as demais ficam iguais. `None` quando alguma parcela ficaria sem valor.
pub fn dividir(total_centavos: i64, parcelas: i64) -> Option<(i64, i64)> {
    if parcelas < 1 || total_centavos < parcelas {
        return None;
    }
    let demais = total_centavos / parcelas;
    Some((total_centavos - demais * (parcelas - 1), demais))
}

#[cfg(test)]
mod tests {
    use super::dividir;

    #[test]
    fn parcelas_somam_o_total_com_o_resto_na_primeira() {
        assert_eq!(dividir(30000, 1), Some((30000, 30000)));
        assert_eq!(dividir(30000, 3), Some((10000, 10000)));
        assert_eq!(dividir(10000, 3), Some((3334, 3333)));
        let (primeira, demais) = dividir(99999, 7).unwrap();
        assert_eq!(primeira + demais * 6, 99999);
        assert_eq!(dividir(2, 3), None);
        assert_eq!(dividir(100, 0), None);
    }
}

//! Estoque (F8, RF-12, RF-13). No banco as quantidades são NUMERIC(12,3); no Rust e na tela andam em
//! milésimos da unidade (`i64`), sem ponto flutuante.

pub const UNIDADES: [&str; 5] = ["un", "kg", "g", "l", "ml"];

/// Maior quantidade que cabe em NUMERIC(12,3): 999.999.999,999.
const MAXIMO: i64 = 999_999_999_999;

/// Lê uma quantidade digitada ("2", "0,150", "1.5") em milésimos. Aceita até três casas decimais e não
/// aceita negativo.
pub fn milesimos(texto: &str) -> Result<i64, String> {
    let invalida = || "Quantidade inválida: use números, como 2 ou 0,150.".to_string();
    let texto = texto.trim().replace(',', ".");
    let (inteira, decimal) = texto.split_once('.').unwrap_or((&texto, ""));
    if inteira.is_empty() && decimal.is_empty()
        || !inteira.chars().all(|c| c.is_ascii_digit())
        || !decimal.chars().all(|c| c.is_ascii_digit())
    {
        return Err(invalida());
    }
    if decimal.len() > 3 {
        return Err("Use no máximo três casas decimais.".to_string());
    }
    if inteira.len() > 9 {
        return Err(invalida());
    }
    let inteira: i64 = if inteira.is_empty() {
        0
    } else {
        inteira.parse().map_err(|_| invalida())?
    };
    let decimal: i64 = format!("{decimal:0<3}").parse().map_err(|_| invalida())?;
    let total = inteira * 1000 + decimal;
    if total > MAXIMO {
        return Err(invalida());
    }
    Ok(total)
}

/// O custo médio anda em décimos de milésimo de centavo: `NUMERIC(14,4)` de centavos no banco.
pub const ESCALA_DO_CUSTO: i64 = 10_000;

/// Custo médio ponderado depois de uma entrada (RF-12 CA4). Saldo e entrada em milésimos; custos na
/// `ESCALA_DO_CUSTO`, o da entrada por unidade do insumo. Com saldo zerado ou negativo (venda sem
/// internet abaixo de zero, H55) o custo antigo não pesa: vale o da entrada.
pub fn custo_medio(saldo: i64, custo_atual: i64, entrada: i64, custo_da_entrada: i64) -> i64 {
    if saldo <= 0 {
        return custo_da_entrada;
    }
    let soma = saldo as i128 * custo_atual as i128 + entrada as i128 * custo_da_entrada as i128;
    let total = (saldo + entrada) as i128;
    ((soma + total / 2) / total) as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quantidade_digitada_vira_milesimos() {
        assert_eq!(milesimos("2"), Ok(2000));
        assert_eq!(milesimos("0,150"), Ok(150));
        assert_eq!(milesimos(" 1.5 "), Ok(1500));
        assert_eq!(milesimos(",25"), Ok(250));
        assert_eq!(milesimos("0"), Ok(0));
        assert_eq!(milesimos("999999999,999"), Ok(999_999_999_999));
    }

    #[test]
    fn quantidade_fora_do_formato_e_recusada() {
        for texto in ["", "-1", "1,2,3", "abc", "1e3", "1000000000"] {
            assert!(milesimos(texto).is_err(), "{texto:?}");
        }
        assert_eq!(
            milesimos("0,1234"),
            Err("Use no máximo três casas decimais.".to_string())
        );
    }

    #[test]
    fn custo_medio_pondera_saldo_e_entrada() {
        let reais = |centavos: i64| centavos * ESCALA_DO_CUSTO;
        // 10 kg a R$ 20,00 + 5 kg a R$ 26,00 = R$ 22,00 o kg.
        assert_eq!(custo_medio(10_000, reais(2000), 5_000, reais(2600)), reais(2200));
        // Primeira entrada: vale o custo dela.
        assert_eq!(custo_medio(0, 0, 3_000, reais(1250)), reais(1250));
        // Saldo negativo não puxa o custo: vale o da entrada.
        assert_eq!(custo_medio(-2_000, reais(900), 5_000, reais(1000)), reais(1000));
        // 3 un a R$ 1,00 + 1 un a R$ 2,00 = R$ 1,25; 1 un a R$ 1,00 + 2 un a R$ 1,00 + 1 centavo arredonda.
        assert_eq!(custo_medio(3_000, reais(100), 1_000, reais(200)), reais(125));
        assert_eq!(custo_medio(1_000, reais(100), 2_000, reais(101)), 1_006_667);
        // Quantidade fracionada: 0,250 kg a R$ 40,00 + 0,750 kg a R$ 48,00 = R$ 46,00.
        assert_eq!(custo_medio(250, reais(4000), 750, reais(4800)), reais(4600));
    }
}

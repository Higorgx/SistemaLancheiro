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
}

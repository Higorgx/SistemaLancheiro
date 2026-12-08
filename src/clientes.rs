//! Cliente da loja (H47, RF-25 CA1 e CA2): telefone com DDD e CPF ou CNPJ com dígito verificador.
//! O que entra com máscara é guardado só com os dígitos.

use crate::pix::{cnpj_valido, cpf_valido};

/// Telefone brasileiro com DDD: 10 dígitos (fixo) ou 11 começando por 9 depois do DDD (celular).
/// Aceita máscara e o 55 do país na frente.
pub fn validar_telefone(telefone: &str) -> Result<String, &'static str> {
    const ERRO: &str = "Telefone inválido: use o DDD e o número, como (11) 98765-4321.";
    if !telefone.chars().all(|c| c.is_ascii_digit() || " ()-+".contains(c)) {
        return Err(ERRO);
    }
    let digitos: String = telefone.chars().filter(char::is_ascii_digit).collect();
    let numero = match digitos.len() {
        12 | 13 => digitos.strip_prefix("55").unwrap_or(&digitos),
        _ => &digitos,
    };
    let bytes = numero.as_bytes();
    let valido = match numero.len() {
        10 => true,
        11 => bytes[2] == b'9',
        _ => false,
    } && bytes[0] != b'0'
        && bytes[1] != b'0';
    if valido { Ok(numero.to_string()) } else { Err(ERRO) }
}

/// CPF (11 dígitos) ou CNPJ (14), opcional: vazio vira `None`.
pub fn validar_documento(documento: Option<&str>) -> Result<Option<String>, &'static str> {
    const ERRO: &str = "CPF ou CNPJ inválido: confira os números.";
    let documento = documento.map(str::trim).unwrap_or_default();
    if documento.is_empty() {
        return Ok(None);
    }
    if !documento.chars().all(|c| c.is_ascii_digit() || "./- ".contains(c)) {
        return Err(ERRO);
    }
    let digitos: String = documento.chars().filter(char::is_ascii_digit).collect();
    match digitos.len() {
        11 if cpf_valido(&digitos) => Ok(Some(digitos)),
        14 if cnpj_valido(&digitos) => Ok(Some(digitos)),
        _ => Err(ERRO),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn telefone_com_ddd() {
        assert_eq!(validar_telefone("(11) 98765-4321"), Ok("11987654321".into()));
        assert_eq!(validar_telefone("+55 51 3333-4444"), Ok("5133334444".into()));
        assert_eq!(validar_telefone("5511987654321"), Ok("11987654321".into()));
        for invalido in [
            "",
            "98765-4321",
            "(01) 98765-4321",
            "(10) 98765-4321",
            "(11) 88765-4321",
            "(11) 3333-444",
            "11 9876a-4321",
            "119876543210",
        ] {
            assert!(validar_telefone(invalido).is_err(), "{invalido}");
        }
    }

    #[test]
    fn cpf_ou_cnpj_opcional() {
        assert_eq!(validar_documento(None), Ok(None));
        assert_eq!(validar_documento(Some("  ")), Ok(None));
        assert_eq!(
            validar_documento(Some("529.982.247-25")),
            Ok(Some("52998224725".into()))
        );
        assert_eq!(
            validar_documento(Some("11.222.333/0001-81")),
            Ok(Some("11222333000181".into()))
        );
        for invalido in [
            "529.982.247-24",
            "111.111.111-11",
            "11.222.333/0001-80",
            "1234",
            "52998224725x",
        ] {
            assert!(validar_documento(Some(invalido)).is_err(), "{invalido}");
        }
    }
}

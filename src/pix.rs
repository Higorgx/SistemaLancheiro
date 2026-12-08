//! Pix pela chave (modo 1 da RN-15, D-23). Chave da loja validada conforme o tipo (H100, RF-10 CA5)
//! e mascarada para quem não é Proprietário (RN-16).

use laravel::str::Uuid;

/// Valida a chave conforme o tipo e devolve a forma guardada: CPF e CNPJ só com dígitos, e-mail em
/// minúsculas, telefone como `+55DDNNNNNNNNN`, chave aleatória como UUID em minúsculas.
pub fn validar_chave(tipo: &str, chave: &str) -> Result<String, String> {
    let chave = chave.trim();
    let digitos: String = chave.chars().filter(char::is_ascii_digit).collect();
    match tipo {
        "cpf" if cpf_valido(&digitos) && chave.chars().all(|c| c.is_ascii_digit() || ".-".contains(c)) => Ok(digitos),
        "cpf" => Err("CPF inválido: confira os 11 números.".to_string()),
        "cnpj" if cnpj_valido(&digitos) && chave.chars().all(|c| c.is_ascii_digit() || "./-".contains(c)) => {
            Ok(digitos)
        }
        "cnpj" => Err("CNPJ inválido: confira os 14 números.".to_string()),
        "email" => {
            let email = chave.to_lowercase();
            let valido = email.chars().count() <= 77
                && !email.contains(char::is_whitespace)
                && email.split_once('@').is_some_and(|(nome, dominio)| {
                    !nome.is_empty()
                        && !dominio.contains('@')
                        && dominio.split('.').count() >= 2
                        && dominio.split('.').all(|parte| !parte.is_empty())
                });
            if valido {
                Ok(email)
            } else {
                Err("E-mail inválido.".to_string())
            }
        }
        "telefone" => {
            let limpo: String = chave.chars().filter(|c| !" ()-".contains(*c)).collect();
            let numero = limpo.strip_prefix("+55").unwrap_or("");
            let valido = numero.chars().all(|c| c.is_ascii_digit())
                && matches!(numero.len(), 10 | 11)
                && !numero.starts_with('0')
                && !numero[1..].starts_with('0');
            if valido {
                Ok(format!("+55{numero}"))
            } else {
                Err("Telefone inválido: use +55, o DDD e o número.".to_string())
            }
        }
        "aleatoria" => Uuid::parse_str(chave)
            .map(|uuid| uuid.hyphenated().to_string())
            .map_err(|_| "Chave aleatória inválida: cole a chave como o banco mostra.".to_string()),
        _ => Err("Escolha o tipo da chave.".to_string()),
    }
}

fn digito(soma: u32) -> u32 {
    let resto = soma % 11;
    if resto < 2 { 0 } else { 11 - resto }
}

fn cpf_valido(digitos: &str) -> bool {
    let numeros: Vec<u32> = digitos.chars().filter_map(|c| c.to_digit(10)).collect();
    if numeros.len() != 11 || numeros.iter().all(|&n| n == numeros[0]) {
        return false;
    }
    let primeiro = digito((0..9).map(|i| numeros[i] * (10 - i as u32)).sum());
    let segundo = digito((0..10).map(|i| numeros[i] * (11 - i as u32)).sum());
    numeros[9] == primeiro && numeros[10] == segundo
}

fn cnpj_valido(digitos: &str) -> bool {
    let numeros: Vec<u32> = digitos.chars().filter_map(|c| c.to_digit(10)).collect();
    if numeros.len() != 14 || numeros.iter().all(|&n| n == numeros[0]) {
        return false;
    }
    const PESOS: [u32; 13] = [6, 5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
    let primeiro = digito((0..12).map(|i| numeros[i] * PESOS[i + 1]).sum());
    let segundo = digito((0..13).map(|i| numeros[i] * PESOS[i]).sum());
    numeros[12] == primeiro && numeros[13] == segundo
}

/// Máscara da chave (RN-16): os dois primeiros e os dois últimos caracteres, o resto em `*`.
pub fn mascarar(chave: &str) -> String {
    let letras: Vec<char> = chave.chars().collect();
    if letras.len() <= 4 {
        return "*".repeat(letras.len());
    }
    let meio = "*".repeat(letras.len() - 4);
    format!(
        "{}{meio}{}",
        letras[..2].iter().collect::<String>(),
        letras[letras.len() - 2..].iter().collect::<String>()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf_e_cnpj_conferem_o_digito_verificador() {
        assert_eq!(validar_chave("cpf", "529.982.247-25"), Ok("52998224725".to_string()));
        assert!(validar_chave("cpf", "529.982.247-24").is_err());
        assert!(validar_chave("cpf", "111.111.111-11").is_err());
        assert!(validar_chave("cpf", "5299822472").is_err());
        assert_eq!(
            validar_chave("cnpj", "11.222.333/0001-81"),
            Ok("11222333000181".to_string())
        );
        assert!(validar_chave("cnpj", "11.222.333/0001-82").is_err());
        assert!(validar_chave("cnpj", "00.000.000/0000-00").is_err());
    }

    #[test]
    fn email_telefone_e_aleatoria() {
        assert_eq!(
            validar_chave("email", " Loja@Ze.com.br "),
            Ok("loja@ze.com.br".to_string())
        );
        assert!(validar_chave("email", "loja@ze").is_err());
        assert!(validar_chave("email", "loja ze@ze.com").is_err());
        assert!(validar_chave("email", "@ze.com").is_err());
        assert_eq!(
            validar_chave("telefone", "+55 (51) 99876-5432"),
            Ok("+5551998765432".to_string())
        );
        assert_eq!(
            validar_chave("telefone", "+555133334444"),
            Ok("+555133334444".to_string())
        );
        assert!(validar_chave("telefone", "51998765432").is_err());
        assert!(validar_chave("telefone", "+55 (05) 99876-5432").is_err());
        assert!(validar_chave("telefone", "+55 51 9987").is_err());
        assert_eq!(
            validar_chave("aleatoria", "123E4567-E89B-12D3-A456-426614174000"),
            Ok("123e4567-e89b-12d3-a456-426614174000".to_string())
        );
        assert!(validar_chave("aleatoria", "não é uuid").is_err());
        assert!(validar_chave("outro", "x").is_err());
    }

    #[test]
    fn mascara_deixa_so_as_pontas() {
        assert_eq!(mascarar("52998224725"), "52*******25");
        assert_eq!(mascarar("loja@ze.com.br"), "lo**********br");
        assert_eq!(mascarar("abc"), "***");
    }
}

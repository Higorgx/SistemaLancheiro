//! Pix pela chave (modo 1 da RN-15, D-23). Chave da loja validada conforme o tipo (H100, RF-10 CA5)
//! e mascarada para quem não é Proprietário (RN-16).

use std::collections::BTreeMap;

use laravel::str::Uuid;
use serde::Deserialize;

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

pub(crate) fn cpf_valido(digitos: &str) -> bool {
    let numeros: Vec<u32> = digitos.chars().filter_map(|c| c.to_digit(10)).collect();
    if numeros.len() != 11 || numeros.iter().all(|&n| n == numeros[0]) {
        return false;
    }
    let primeiro = digito((0..9).map(|i| numeros[i] * (10 - i as u32)).sum());
    let segundo = digito((0..10).map(|i| numeros[i] * (11 - i as u32)).sum());
    numeros[9] == primeiro && numeros[10] == segundo
}

pub(crate) fn cnpj_valido(digitos: &str) -> bool {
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

/// Dados que vão no BR Code do Pix pela chave (padrão EMV MPM do Banco Central, D-23).
#[derive(Debug, Clone, Deserialize)]
pub struct Cobranca {
    pub chave: String,
    pub recebedor: String,
    pub cidade: String,
    pub valor_centavos: i64,
    /// UUID da venda; vai como identificador da transação (campo 62-05).
    pub venda: Uuid,
}

fn campo(id: &str, valor: &str) -> String {
    format!("{id}{:02}{valor}", valor.chars().count())
}

/// Nome e cidade só com letras sem acento, no limite do padrão.
fn texto_do_padrao(texto: &str, limite: usize) -> String {
    texto
        .trim()
        .chars()
        .map(|letra| crate::impressao::escpos::sem_acento(letra) as char)
        .take(limite)
        .collect()
}

/// Identificador da transação: os 25 primeiros dígitos do UUID da venda, sem hífen.
pub fn txid_da_venda(venda: Uuid) -> String {
    venda.simple().to_string()[..25].to_string()
}

/// CRC16-CCITT (polinômio 0x1021, início 0xFFFF), como pede o BR Code.
pub fn crc16(texto: &str) -> String {
    let mut crc: u16 = 0xFFFF;
    for byte in texto.bytes() {
        crc ^= (byte as u16) << 8;
        for _ in 0..8 {
            crc = if crc & 0x8000 != 0 {
                (crc << 1) ^ 0x1021
            } else {
                crc << 1
            };
        }
    }
    format!("{crc:04X}")
}

/// Copia e cola do Pix com a chave, o valor exato e o identificador da venda.
pub fn br_code(cobranca: &Cobranca) -> String {
    let conta = campo("00", "br.gov.bcb.pix") + &campo("01", &cobranca.chave);
    let valor = format!("{}.{:02}", cobranca.valor_centavos / 100, cobranca.valor_centavos % 100);
    let sem_crc = [
        campo("00", "01"),
        campo("01", "12"),
        campo("26", &conta),
        campo("52", "0000"),
        campo("53", "986"),
        campo("54", &valor),
        campo("58", "BR"),
        campo("59", &texto_do_padrao(&cobranca.recebedor, 25)),
        campo("60", &texto_do_padrao(&cobranca.cidade, 15)),
        campo("62", &campo("05", &txid_da_venda(cobranca.venda))),
    ]
    .concat()
        + "6304";
    let crc = crc16(&sem_crc);
    sem_crc + &crc
}

/// Lê um BR Code campo a campo (os campos 26 e 62 com os subcampos como `26.01`) e confere o CRC.
pub fn decodificar(codigo: &str) -> Result<BTreeMap<String, String>, String> {
    let Some(sem_crc) = codigo.len().checked_sub(4).and_then(|fim| codigo.get(..fim)) else {
        return Err("Código curto demais.".to_string());
    };
    if !sem_crc.ends_with("6304") || crc16(sem_crc) != codigo[sem_crc.len()..] {
        return Err("CRC não confere.".to_string());
    }
    let mut campos = BTreeMap::new();
    ler_campos(sem_crc.strip_suffix("6304").unwrap_or_default(), "", &mut campos)?;
    campos.insert("63".to_string(), codigo[sem_crc.len()..].to_string());
    Ok(campos)
}

fn ler_campos(mut texto: &str, prefixo: &str, campos: &mut BTreeMap<String, String>) -> Result<(), String> {
    while !texto.is_empty() {
        let (id, resto) = texto.split_at_checked(2).ok_or("Campo sem identificador.")?;
        let (tamanho, resto) = resto.split_at_checked(2).ok_or("Campo sem tamanho.")?;
        let tamanho: usize = tamanho.parse().map_err(|_| "Tamanho inválido.")?;
        if resto.chars().count() < tamanho {
            return Err(format!("Campo {prefixo}{id} cortado."));
        }
        let fim = resto
            .char_indices()
            .nth(tamanho)
            .map_or(resto.len(), |(posicao, _)| posicao);
        let (valor, resto) = resto.split_at(fim);
        if prefixo.is_empty() && (id == "26" || id == "62") {
            ler_campos(valor, &format!("{id}."), campos)?;
        } else {
            campos.insert(format!("{prefixo}{id}"), valor.to_string());
        }
        texto = resto;
    }
    Ok(())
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

    #[test]
    fn crc_do_exemplo_do_banco_central() {
        let exemplo = "00020126580014br.gov.bcb.pix0136123e4567-e12b-12d1-a456-4266554400005204000053039865802BR5913Fulano de Tal6008BRASILIA62070503***6304";
        assert_eq!(crc16(exemplo), "1D3D");
    }

    #[test]
    fn vetores_compartilhados_com_o_navegador() {
        #[derive(Deserialize)]
        struct Vetor {
            entrada: Cobranca,
            codigo: String,
            campos: BTreeMap<String, String>,
        }
        let vetores: Vec<Vetor> =
            serde_json::from_str(include_str!("../tests/fixtures/pix.json")).expect("tests/fixtures/pix.json");
        assert!(vetores.len() >= 3);
        for vetor in vetores {
            assert_eq!(br_code(&vetor.entrada), vetor.codigo);
            assert_eq!(decodificar(&vetor.codigo), Ok(vetor.campos));
        }
    }

    #[test]
    fn decodificador_recusa_crc_errado_ou_codigo_cortado() {
        let codigo = br_code(&Cobranca {
            chave: "loja@ze.com.br".to_string(),
            recebedor: "Lancheria do Zé".to_string(),
            cidade: "São Paulo".to_string(),
            valor_centavos: 4300,
            venda: Uuid::parse_str("0d7c8f3e-1a2b-4c5d-8e9f-001122334455").unwrap(),
        });
        let trocado = codigo.replace("43.00", "34.00");
        assert_eq!(decodificar(&trocado), Err("CRC não confere.".to_string()));
        assert!(decodificar(&codigo[..20]).is_err());
        assert!(decodificar("").is_err());
    }
}

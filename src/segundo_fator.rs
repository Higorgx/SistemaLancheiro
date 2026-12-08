//! Segundo fator por aplicativo autenticador, TOTP da RFC 6238 (H25, RNF-12): HMAC-SHA1, 6 dígitos,
//! passo de 30 segundos e tolerância de um passo para cada lado.

use data_encoding::BASE32_NOPAD;
use hmac::{Hmac, KeyInit, Mac};
use laravel::crypt;
use laravel::db;
use sha1::Sha1;

use crate::tenant::na_plataforma;

const PASSO_EM_SEGUNDOS: i64 = 30;

/// Segredo novo, em base32, como o aplicativo autenticador espera.
pub fn gerar_segredo() -> String {
    let bytes: String = laravel::str::random(32);
    BASE32_NOPAD.encode(bytes.as_bytes())
}

/// Endereço `otpauth://` para o aplicativo autenticador (digitado ou lido de QR Code).
pub fn uri(email: &str, segredo: &str) -> String {
    format!("otpauth://totp/Lancheiro:{email}?secret={segredo}&issuer=Lancheiro&digits=6&period=30")
}

fn agora() -> i64 {
    laravel::time::Timestamp::now().as_second()
}

/// Código de 6 dígitos do `passo` (RFC 4226, truncamento dinâmico).
pub fn codigo(segredo: &str, passo: i64) -> Option<String> {
    let chave = BASE32_NOPAD.decode(segredo.as_bytes()).ok()?;
    let mut mac = Hmac::<Sha1>::new_from_slice(&chave).ok()?;
    mac.update(&passo.to_be_bytes());
    let hash = mac.finalize().into_bytes();
    let inicio = (hash[hash.len() - 1] & 0x0f) as usize;
    let numero = u32::from_be_bytes(hash[inicio..inicio + 4].try_into().ok()?) & 0x7fff_ffff;
    Some(format!("{:06}", numero % 1_000_000))
}

/// Código válido agora, para o teste e para quem gera o código fora do aplicativo.
pub fn codigo_agora(segredo: &str) -> Option<String> {
    codigo(segredo, agora() / PASSO_EM_SEGUNDOS)
}

/// Passo do código digitado, se ele vale agora (um passo de tolerância) e é mais novo que `ultimo`.
pub fn conferir(segredo: &str, digitado: &str, ultimo: Option<i64>) -> Option<i64> {
    let digitado = digitado.trim();
    let atual = agora() / PASSO_EM_SEGUNDOS;
    [atual - 1, atual, atual + 1]
        .into_iter()
        .filter(|passo| ultimo.is_none_or(|ultimo| *passo > ultimo))
        .find(|passo| codigo(segredo, *passo).is_some_and(|esperado| esperado == digitado))
}

/// Segredo (já decifrado) e último passo usado de quem tem o fator ativo.
pub async fn do_usuario(usuario_id: u64) -> laravel::Result<Option<(String, Option<i64>)>> {
    let id = usuario_id as i64;
    let linha = na_plataforma(async |tx| {
        db::query!(tx, "SELECT totp_segredo, totp_ultimo_passo FROM users WHERE id = {id}")
            .select_as::<(Option<String>, Option<i64>)>()
            .await
    })
    .await?
    .into_iter()
    .next();
    match linha {
        Some((Some(cifrado), ultimo)) => Ok(Some((crypt::decrypt_string(&cifrado)?, ultimo))),
        _ => Ok(None),
    }
}

/// Liga o fator com o segredo confirmado e o passo do código que confirmou.
pub async fn ativar(usuario_id: u64, segredo: &str, passo: i64) -> laravel::Result<()> {
    let (id, cifrado) = (usuario_id as i64, crypt::encrypt_string(segredo)?);
    na_plataforma(async |tx| {
        db::query!(
            tx,
            "UPDATE users SET totp_segredo = {cifrado}, totp_ultimo_passo = {passo}, updated_at = now() WHERE id = {id}"
        )
        .update()
        .await
    })
    .await?;
    Ok(())
}

/// Guarda o passo usado no login: o mesmo código não entra duas vezes.
pub async fn registrar_passo(usuario_id: u64, passo: i64) -> laravel::Result<()> {
    let id = usuario_id as i64;
    na_plataforma(async |tx| {
        db::query!(tx, "UPDATE users SET totp_ultimo_passo = {passo} WHERE id = {id}")
            .update()
            .await
    })
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Vetor da RFC 6238 (apêndice B), SHA1, T = 59 s: 94287082, os 6 últimos dígitos são 287082.
    #[test]
    fn segue_a_rfc_6238() {
        let segredo = BASE32_NOPAD.encode(b"12345678901234567890");
        assert_eq!(codigo(&segredo, 59 / 30).as_deref(), Some("287082"));
        assert_eq!(codigo(&segredo, 1_111_111_109 / 30).as_deref(), Some("081804"));
    }
}

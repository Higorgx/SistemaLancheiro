//! Mercado Pago (RF-11, Fase 12): o que dá para conferir sem sandbox.
//! Escolha e fontes em docs/pesquisa-pagamentos-fiscal-hospedagem.md, Parte 1.

use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

use super::iguais_em_tempo_constante;

/// Texto que o Mercado Pago assina: `id:<data.id>;request-id:<x-request-id>;ts:<ts>;`.
/// Item ausente sai do texto; o `data.id` vai em minúsculas.
fn manifesto(data_id: Option<&str>, request_id: Option<&str>, ts: &str) -> String {
    let mut texto = String::new();
    if let Some(id) = data_id.filter(|id| !id.is_empty()) {
        texto.push_str(&format!("id:{};", id.to_lowercase()));
    }
    if let Some(request_id) = request_id.filter(|id| !id.is_empty()) {
        texto.push_str(&format!("request-id:{request_id};"));
    }
    texto.push_str(&format!("ts:{ts};"));
    texto
}

/// Confere o cabeçalho `x-signature` (`ts=...,v1=...`) com o segredo do webhook da aplicação.
/// Assinatura válida só prova a origem: a baixa ainda consulta o pagamento na API com o token da loja.
pub fn verificar_assinatura(
    x_signature: &str,
    x_request_id: Option<&str>,
    data_id: Option<&str>,
    segredo: &str,
) -> bool {
    let mut ts = None;
    let mut v1 = None;
    for parte in x_signature.split(',') {
        match parte.trim().split_once('=') {
            Some(("ts", valor)) => ts = Some(valor.trim()),
            Some(("v1", valor)) => v1 = Some(valor.trim()),
            _ => {}
        }
    }
    let (Some(ts), Some(v1)) = (ts, v1) else {
        return false;
    };
    if segredo.is_empty() || ts.is_empty() {
        return false;
    }
    let mut mac = Hmac::<Sha256>::new_from_slice(segredo.as_bytes()).expect("HMAC aceita chave de qualquer tamanho");
    mac.update(manifesto(data_id, x_request_id, ts).as_bytes());
    iguais_em_tempo_constante(&hex::encode(mac.finalize().into_bytes()), &v1.to_lowercase())
}

#[cfg(test)]
mod testes {
    use super::verificar_assinatura;

    // Vetores gerados à parte com o `hmac` do Python, sobre os manifestos do comentário de cada caso.
    const TS: &str = "1742505638683";

    #[test]
    fn aceita_assinatura_com_os_tres_itens() {
        // id:123456;request-id:bb56a2f1-6aae-46ac-982e-9dcd3581d08e;ts:1742505638683;
        let cabecalho = format!("ts={TS},v1=5023cbe9cab59a771f066474fc4889f3def17cc04e05e8c531946c6b4d61cbe2");
        assert!(verificar_assinatura(
            &cabecalho,
            Some("bb56a2f1-6aae-46ac-982e-9dcd3581d08e"),
            Some("123456"),
            "segredo-de-teste",
        ));
    }

    #[test]
    fn data_id_alfanumerico_entra_em_minusculas() {
        // id:abc123def;request-id:req-1;ts:1742505638683;
        let cabecalho = format!("ts={TS}, v1=7dccb6c9bd9d26fd46712e4ee6c17fa1a5129694b3f6caa6036f283562279793");
        assert!(verificar_assinatura(
            &cabecalho,
            Some("req-1"),
            Some("ABC123DEF"),
            "segredo-de-teste"
        ));
    }

    #[test]
    fn item_ausente_sai_do_manifesto() {
        // request-id:req-2;ts:1742505638683;
        let sem_id = format!("ts={TS},v1=b6d43cffac3cdd3d40e54979e2c3e0571301d121d0341de3c9c87b0676369d6a");
        assert!(verificar_assinatura(&sem_id, Some("req-2"), None, "segredo-de-teste"));
        // id:123456;ts:1742505638683;
        let sem_request_id = format!("ts={TS},v1=d80ccb8129901af43fa44b77524ea4befef6ff64bd4d14a5e733c9a5bdae62dc");
        assert!(verificar_assinatura(
            &sem_request_id,
            None,
            Some("123456"),
            "outro-segredo"
        ));
    }

    #[test]
    fn recusa_segredo_dado_ou_cabecalho_errado() {
        let valido = format!("ts={TS},v1=5023cbe9cab59a771f066474fc4889f3def17cc04e05e8c531946c6b4d61cbe2");
        let request_id = Some("bb56a2f1-6aae-46ac-982e-9dcd3581d08e");
        assert!(!verificar_assinatura(
            &valido,
            request_id,
            Some("123456"),
            "segredo-errado"
        ));
        assert!(!verificar_assinatura(
            &valido,
            request_id,
            Some("123457"),
            "segredo-de-teste"
        ));
        assert!(!verificar_assinatura(&valido, request_id, Some("123456"), ""));
        let outro_ts = valido.replace(TS, "1742505638684");
        assert!(!verificar_assinatura(
            &outro_ts,
            request_id,
            Some("123456"),
            "segredo-de-teste"
        ));
        assert!(!verificar_assinatura(
            "v1=abc",
            request_id,
            Some("123456"),
            "segredo-de-teste"
        ));
        assert!(!verificar_assinatura(
            &format!("ts={TS}"),
            request_id,
            Some("123456"),
            "segredo-de-teste"
        ));
        assert!(!verificar_assinatura(
            "",
            request_id,
            Some("123456"),
            "segredo-de-teste"
        ));
    }
}

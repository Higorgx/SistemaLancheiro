//! Webhook do provedor de cobrança das mensalidades (H153 CA3): token no cabeçalho, conferido em
//! tempo constante; o evento repetido responde 200 e não faz nada.

use laravel::http::Request;
use laravel::prelude::*;
use serde_json::json;

use crate::adapters::cobranca::{ProvedorDeCobranca, provedor_configurado};
use crate::config::services::Provedores;
use crate::plataforma::assinaturas;

/// Cabeçalho que o Asaas usa para o token do webhook.
pub const CABECALHO_DO_TOKEN: &str = "asaas-access-token";

pub async fn store(request: Request) -> laravel::Result<Response> {
    let config = laravel::config();
    let provedores = config.section::<Provedores>();
    let token = request.header(CABECALHO_DO_TOKEN).unwrap_or_default();
    if !provedor_configurado(provedores)?.verificar_webhook(token, &provedores.cobranca_webhook_token) {
        return Err(laravel::abort(401));
    }
    let corpo = request.content().or_abort(400)?;
    let evento: serde_json::Value = serde_json::from_slice(corpo.as_ref()).map_err(|_| laravel::abort(400))?;
    assinaturas::receber_evento(evento).await?;
    Ok(Json(json!({ "recebido": true })).into_response())
}

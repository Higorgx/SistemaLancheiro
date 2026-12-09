//! Webhook da integração de WhatsApp (H74 CA1, CA4): a API oficial ou o serviço por QR Code entrega
//! o pedido assinado com o segredo da loja; sem modo integrado, a loja recusa pedido externo.

use laravel::db;
use laravel::http::{Request, StatusCode};
use laravel::prelude::*;
use serde_json::json;

use crate::adapters::whatsapp::{ProvedorWhatsApp, provedor_configurado};
use crate::config::services::Provedores;
use crate::tenant::{em_loja, na_plataforma};
use crate::whatsapp::{PedidoRecebido, Recebido, integrado, modo, receber};

pub const CABECALHO_DA_ASSINATURA: &str = "x-lancheiro-assinatura";

pub async fn store(Params(loja): Params<String>, request: Request) -> laravel::Result<Response> {
    let public_id = loja;
    let loja = na_plataforma(async move |tx| {
        db::query!(tx, "SELECT id FROM lojas WHERE public_id::text = {public_id}")
            .scalar::<i64>()
            .await
    })
    .await?
    .ok_or_else(|| laravel::abort(404))?;
    let (modo, segredo) = em_loja(loja, async |tx| {
        let segredo = db::query!(tx, "SELECT whatsapp_segredo FROM configuracoes_loja")
            .scalar::<String>()
            .await?
            .unwrap_or_default();
        Ok((modo(tx).await?, segredo))
    })
    .await?;
    if !integrado(&modo) {
        return Err(laravel::abort(403));
    }
    let corpo = request.content().or_abort(400)?;
    let assinatura = request.header(CABECALHO_DA_ASSINATURA).unwrap_or_default();
    let provedor = provedor_configurado(laravel::config().section::<Provedores>())?;
    if !provedor.verificar_webhook(corpo.as_ref(), assinatura, &segredo) {
        return Err(laravel::abort(401));
    }
    let pedido: PedidoRecebido = serde_json::from_slice(corpo.as_ref()).map_err(|_| laravel::abort(400))?;
    Ok(match receber(loja, pedido).await? {
        Recebido::Criado(numero) => (
            StatusCode::CREATED,
            Json(json!({ "estado": "criado", "numero": numero })),
        )
            .into_response(),
        Recebido::Pendente(motivo) => (
            StatusCode::ACCEPTED,
            Json(json!({ "estado": "pendente", "motivo": motivo })),
        )
            .into_response(),
    })
}

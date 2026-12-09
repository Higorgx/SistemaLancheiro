//! Conectar e desconectar o WhatsApp por QR Code (H97, RF-17 CA5, CA6, CA12). Só o Proprietário,
//! e só depois de confirmar o aviso; o aceite fica na auditoria.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Request;
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};
use serde_json::json;

use crate::acesso::{autorizar, exigir, loja_ativa};
use crate::adapters::whatsapp::WhatsAppPorQrCode;
use crate::models::{Loja, User};
use crate::permissoes::Permissao;
use crate::tenant::{em_loja, na_plataforma};
use crate::whatsapp::ESTADOS;

pub const AVISO: &str = "A conexão por QR Code não é oficial: pode cair ou levar ao bloqueio do número. \
O cardápio por link continua funcionando sem ela.";

#[laravel::input]
pub struct Conexao {
    #[serde(default)]
    aceite: bool,
}

impl ValidatesRequest for Conexao {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::Configuracao).await
    }
}

pub async fn store(usuario: Authenticated<User>, Valid(dados): Valid<Conexao>) -> laravel::Result<Redirect> {
    if !dados.aceite {
        invalid!(aceite => "Confirme que leu o aviso antes de conectar.");
    }
    let loja = loja_ativa()?;
    if !crate::acesso::modulos(loja).await?.whatsapp {
        return Err(laravel::abort(404));
    }
    let public_id = na_plataforma(async |_| Loja::find(loja).await)
        .await?
        .ok_or_else(|| laravel::abort(404))?
        .public_id;
    let segredo = em_loja(loja, async |tx| {
        db::query!(tx, "SELECT whatsapp_segredo FROM configuracoes_loja")
            .scalar::<String>()
            .await
    })
    .await?
    .unwrap_or_default();
    let webhook = format!(
        "{}/webhooks/whatsapp/{public_id}",
        laravel::config().app.url.trim_end_matches('/')
    );
    let Ok(aberta) = WhatsAppPorQrCode::da_loja(loja)
        .chamar("POST", "sessao", json!({ "webhook": webhook, "segredo": segredo }))
        .await
    else {
        invalid!(aceite => "O serviço de WhatsApp não respondeu. Tente de novo em instantes.");
    };
    let estado = aberta["estado"]
        .as_str()
        .filter(|estado| ESTADOS.contains(estado))
        .unwrap_or("conectando")
        .to_string();
    let usuario_id = usuario.id as i64;
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE configuracoes_loja SET whatsapp_modo = 'qrcode', whatsapp_estado = {estado}, updated_at = now()"
        )
        .update()
        .await?;
        let motivo = format!("WhatsApp por QR Code ativado com o aviso aceito: {AVISO}");
        db::query!(
            tx,
            "INSERT INTO auditorias (tenant_id, acao, usuario_id, autorizador_id, motivo, created_at, updated_at)
             VALUES ({loja}, 'whatsapp_qrcode_aceite', {usuario_id}, {usuario_id}, {motivo}, now(), now())"
        )
        .insert()
        .await
    })
    .await?;
    Ok(redirect!(crate::http::handlers::configuracao_do_whatsapp::edit))
}

/// Desconecta a qualquer momento; com o serviço fora do ar, a loja desliga do mesmo jeito.
pub async fn destroy(usuario: Authenticated<User>) -> laravel::Result<Redirect> {
    exigir(usuario.id, Permissao::Configuracao).await?;
    let loja = loja_ativa()?;
    if let Err(erro) = WhatsAppPorQrCode::da_loja(loja)
        .chamar("DELETE", "sessao", json!({}))
        .await
    {
        tracing::warn!("serviço de WhatsApp não encerrou a sessão da loja {loja}: {erro}");
    }
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE configuracoes_loja SET whatsapp_modo = 'desligado', whatsapp_estado = 'desconectado',
                    updated_at = now()"
        )
        .update()
        .await
    })
    .await?;
    Ok(redirect!(crate::http::handlers::configuracao_do_whatsapp::edit))
}

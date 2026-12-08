//! Documentos ativos por ponto (H42, RF-06 CA2, RF-18 CA1 e CA2): cada documento do caixa e do
//! balcão liga e desliga sozinho. Os que ainda não são gerados (C-010) não ligam.

use laravel::db;
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};

use crate::acesso::{autorizar, loja_ativa};
use crate::http::handlers::impressoras;
use crate::impressao::{DOCUMENTOS_ATIVAVEIS, quando_chega};
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[laravel::input]
pub struct Documentos {
    documentos: Vec<String>,
}

impl ValidatesRequest for Documentos {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::Impressoras).await
    }
}

/// Grava a lista inteira: documento marcado ganha linha, desmarcado perde.
pub async fn update(Valid(dados): Valid<Documentos>) -> laravel::Result<Redirect> {
    if dados
        .documentos
        .iter()
        .any(|documento| !DOCUMENTOS_ATIVAVEIS.contains(&documento.as_str()))
    {
        invalid!(documentos => "Documento desconhecido.");
    }
    if let Some(quando) = dados.documentos.iter().find_map(|documento| quando_chega(documento)) {
        invalid!(documentos => format!("Este documento ainda não é impresso. {quando}"));
    }
    let loja = loja_ativa()?;
    em_loja(loja, async |tx| {
        db::query!(tx, "DELETE FROM documentos_ativos").delete().await?;
        for documento in &dados.documentos {
            db::query!(
                tx,
                "INSERT INTO documentos_ativos (tenant_id, documento, created_at, updated_at)
                 VALUES ({loja}, {documento}, now(), now()) ON CONFLICT DO NOTHING"
            )
            .insert()
            .await?;
        }
        Ok(())
    })
    .await?;
    inertia::flash("aviso", "Documentos salvos.")?;
    Ok(redirect!(impressoras::index))
}

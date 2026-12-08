//! Qual impressora atende cada ponto: caixa, balcão e cozinha (H41, RF-06 CA1, CA2).

use laravel::db;
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};

use crate::acesso::{autorizar, loja_ativa};
use crate::http::handlers::impressoras;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[laravel::input]
pub struct Pontos {
    caixa: Option<i64>,
    balcao: Option<i64>,
    cozinha: Option<i64>,
}

impl ValidatesRequest for Pontos {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::Impressoras).await
    }
}

/// Grava os três pontos de uma vez; ponto sem impressora fica sem linha.
pub async fn update(Valid(pontos): Valid<Pontos>) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    let gravado = em_loja(loja, async |tx| {
        db::query!(tx, "DELETE FROM pontos_de_impressao").delete().await?;
        for (ponto, impressora) in [
            ("caixa", pontos.caixa),
            ("balcao", pontos.balcao),
            ("cozinha", pontos.cozinha),
        ] {
            let Some(impressora) = impressora else { continue };
            db::query!(
                tx,
                "INSERT INTO pontos_de_impressao (tenant_id, ponto, impressora_id, created_at, updated_at)
                 VALUES ({loja}, {ponto}, {impressora}, now(), now())"
            )
            .insert()
            .await?;
        }
        Ok(())
    })
    .await;
    match gravado {
        // Impressora de outra loja ou inexistente: a chave composta recusa.
        Err(erro) if db::is_foreign_key_violation(&erro) => invalid!(caixa => "Escolha uma impressora desta loja."),
        resultado => resultado?,
    };
    inertia::flash("aviso", "Pontos de impressão salvos.")?;
    Ok(redirect!(impressoras::index))
}

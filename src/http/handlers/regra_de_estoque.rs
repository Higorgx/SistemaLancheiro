//! Regra de estoque insuficiente da loja (H58, RF-13 CA5 e erro): avisar ou bloquear a venda com
//! internet. É configuração da loja: só o Proprietário muda (RN-14, D-52).

use laravel::db;
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};

use crate::acesso::{autorizar, loja_ativa};
use crate::http::handlers::insumos;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[laravel::input]
pub struct Regra {
    #[validate(required.message("Escolha avisar ou bloquear."))]
    regra: String,
}

impl ValidatesRequest for Regra {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::Configuracao).await
    }
}

pub async fn update(Valid(dados): Valid<Regra>) -> laravel::Result<Redirect> {
    let regra = dados.regra;
    if !matches!(regra.as_str(), "avisar" | "bloquear") {
        invalid!(regra => "Escolha avisar ou bloquear.");
    }
    let loja = loja_ativa()?;
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE configuracoes_loja SET estoque_insuficiente = {regra}, updated_at = now()"
        )
        .update()
        .await
    })
    .await?;
    inertia::flash(
        "aviso",
        if regra == "bloquear" {
            "Venda com internet sem estoque agora é bloqueada."
        } else {
            "Venda sem estoque agora só avisa."
        },
    )?;
    Ok(redirect!(insumos::index))
}

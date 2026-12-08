//! Estação de cada categoria (H43, RF-07 CA2). Sem estação, a categoria vai para a estação padrão.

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
pub struct EstacaoDaCategoria {
    estacao_id: Option<i64>,
}

impl ValidatesRequest for EstacaoDaCategoria {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::Impressoras).await
    }
}

pub async fn update(
    Params(categoria): Params<i64>,
    Valid(dados): Valid<EstacaoDaCategoria>,
) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    let estacao = dados.estacao_id;
    let gravado = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE categorias SET estacao_id = {estacao}, updated_at = now() WHERE id = {categoria}"
        )
        .update()
        .await
    })
    .await;
    match gravado {
        Err(erro) if db::is_foreign_key_violation(&erro) => invalid!(estacao_id => "Escolha uma estação desta loja."),
        Ok(0) => return Err(laravel::abort(404)),
        resultado => resultado?,
    };
    inertia::flash("aviso", "Estação da categoria salva.")?;
    Ok(redirect!(impressoras::index))
}

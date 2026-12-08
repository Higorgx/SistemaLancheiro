//! Ordem das categorias no catálogo e no PDV (H26, RF-12 CA1).

use laravel::db;
use laravel::http::Request;
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;

use crate::acesso::{autorizar, loja_ativa};
use crate::http::handlers::categorias;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[laravel::input]
pub struct NovaOrdem {
    /// Ids das categorias na ordem nova. Id de outra loja não acha linha (RLS) e é ignorado.
    #[validate(required.message("Envie a ordem das categorias."))]
    ids: Vec<i64>,
}

impl ValidatesRequest for NovaOrdem {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::ProdutosEditar).await
    }
}

pub async fn update(Valid(nova): Valid<NovaOrdem>) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    em_loja(loja, async |tx| {
        for (ordem, id) in nova.ids.iter().copied().enumerate() {
            let ordem = ordem as i32;
            db::query!(
                tx,
                "UPDATE categorias SET ordem = {ordem}, updated_at = now() WHERE id = {id} AND tenant_id = {loja}"
            )
            .update()
            .await?;
        }
        Ok(())
    })
    .await?;

    Ok(redirect!(categorias::index))
}

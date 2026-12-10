//! Pausa de pedidos do cardápio (H120 CA1): por alguns minutos ou até a loja retomar. A mesa não pausa.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;

use crate::acesso::{autorizar, exigir, loja_ativa};
use crate::http::handlers::cardapio_digital;
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[laravel::input]
pub struct Pausa {
    /// Sem minutos: pausado até retomar.
    #[validate(min_value(1).message("Pausa inválida."), max_value(720).message("Pausa inválida."))]
    minutos: Option<i32>,
}

impl ValidatesRequest for Pausa {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::ProdutosEditar).await
    }
}

pub async fn store(Valid(pausa): Valid<Pausa>) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    let minutos = pausa.minutos;
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE configuracoes_loja
             SET pausado_ate = coalesce(now() + make_interval(mins => {minutos}::int), 'infinity'),
                 updated_at = now()"
        )
        .update()
        .await
    })
    .await?;
    inertia::flash("aviso", "Pedidos pausados.")?;
    Ok(redirect!(cardapio_digital::edit))
}

pub async fn destroy(usuario: Authenticated<User>) -> laravel::Result<Redirect> {
    exigir(usuario.id, Permissao::ProdutosEditar).await?;
    let loja = loja_ativa()?;
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE configuracoes_loja SET pausado_ate = NULL, updated_at = now()"
        )
        .update()
        .await
    })
    .await?;
    inertia::flash("aviso", "Pedidos retomados.")?;
    Ok(redirect!(cardapio_digital::edit))
}

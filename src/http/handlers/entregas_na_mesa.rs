//! "Entregue na mesa" (D-128): o garçom levou o pedido do QR do balcão até a mesa escolhida.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia;
use laravel::prelude::*;

use crate::acesso::{exigir, loja_ativa};
use crate::http::handlers::mesas;
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

pub async fn store(usuario: Authenticated<User>, Params(venda): Params<i64>) -> laravel::Result<Redirect> {
    exigir(usuario.id, Permissao::VendasCriar).await?;
    let loja = loja_ativa()?;
    let entregue = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE vendas SET status_entrega = 'retirado', updated_at = now()
             WHERE id = {venda} AND levar_na_mesa IS NOT NULL AND status_entrega <> 'retirado'
             RETURNING numero, levar_na_mesa"
        )
        .select_as::<(String, String)>()
        .await
    })
    .await?
    .into_iter()
    .next();
    let Some((numero, mesa)) = entregue else {
        laravel::abort!(404);
    };
    inertia::flash("aviso", format!("Pedido {numero} entregue na mesa {mesa}."))?;
    Ok(redirect!(mesas::index))
}

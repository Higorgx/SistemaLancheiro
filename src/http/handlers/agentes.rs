//! Revogar o agente de impressão (H44 CA2): o token dele deixa de funcionar na hora.

use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::prelude::*;

use crate::acesso::{exigir, loja_ativa};
use crate::http::handlers::impressoras;
use crate::impressao;
use crate::models::User;
use crate::permissoes::Permissao;

pub async fn destroy(usuario: Authenticated<User>, Params(agente): Params<i64>) -> laravel::Result<Redirect> {
    exigir(usuario.id, Permissao::Impressoras).await?;
    if !impressao::revogar_agente(loja_ativa()?, agente).await? {
        return Err(laravel::abort(404));
    }
    inertia::flash("aviso", "Agente revogado. Para voltar a imprimir, gere um novo código.")?;
    Ok(redirect!(impressoras::index))
}

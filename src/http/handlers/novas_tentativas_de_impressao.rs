//! "Tentar de novo" no aviso de falha de impressão do PDV (H45 CA1).

use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::acesso::{exigir, loja_ativa};
use crate::impressao;
use crate::models::User;
use crate::permissoes::Permissao;

pub async fn store(usuario: Authenticated<User>, Params(documento): Params<Uuid>) -> laravel::Result<Redirect> {
    exigir(usuario.id, Permissao::VendasCriar).await?;
    if !impressao::tentar_de_novo(loja_ativa()?, documento).await? {
        return Err(laravel::abort(404));
    }
    inertia::flash("aviso", "Documento de volta à fila de impressão.")?;
    Ok(Redirect::back())
}

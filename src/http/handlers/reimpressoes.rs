//! Reimpressão auditada (H46, RF-08, RF-18 CA5): documento novo ligado ao original, com quem pediu e
//! quando. Vendedor reimprime só o que ele gerou; quem vê todas as vendas reimprime qualquer um.

use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;

use crate::acesso::{exigir, loja_ativa, perfil_na_loja};
use crate::impressao::{self, RecusaDeReimpressao};
use crate::models::User;
use crate::permissoes::Permissao;

/// `true` quando a pessoa só alcança os documentos que ela mesma gerou.
pub async fn so_proprios(loja: i64, usuario_id: i64) -> laravel::Result<bool> {
    Ok(!perfil_na_loja(loja, usuario_id)
        .await?
        .is_some_and(|perfil| perfil.permissoes().contains(&Permissao::VendasVerTodas)))
}

pub async fn store(usuario: Authenticated<User>, Params(documento): Params<Uuid>) -> laravel::Result<Redirect> {
    exigir(usuario.id, Permissao::Reimprimir).await?;
    let loja = loja_ativa()?;
    let usuario_id = usuario.id as i64;
    let so_proprios = so_proprios(loja, usuario_id).await?;
    match impressao::reimprimir(loja, documento, usuario_id, so_proprios).await? {
        Ok(_) => {}
        Err(RecusaDeReimpressao::NaoEncontrado) => return Err(laravel::abort(404)),
        Err(RecusaDeReimpressao::DeOutraPessoa) => return Err(laravel::abort(403)),
        Err(RecusaDeReimpressao::AindaNaoImpresso) => {
            invalid!(documento => "Este documento ainda não foi impresso. Se falhou, use Tentar de novo.")
        }
    }
    inertia::flash("aviso", "Reimpressão enviada para a fila.")?;
    Ok(Redirect::back())
}

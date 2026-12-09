//! Reenvio de convite pendente, no máximo um a cada 5 minutos por convite.

use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::acesso::{exigir, loja_ativa, perfil_na_loja};
use crate::convites::{self, RecusaDeReenvio};
use crate::http::handlers::usuarios;
use crate::models::{Loja, User};
use crate::permissoes::Permissao;
use crate::tenant::na_plataforma;

pub async fn store(usuario: Authenticated<User>, Params(convite): Params<i64>) -> laravel::Result<Redirect> {
    exigir(usuario.id, Permissao::VendedoresGerenciar).await?;
    let loja_id = loja_ativa()?;
    let permissoes = perfil_na_loja(loja_id, usuario.id as i64)
        .await?
        .map(|perfil| perfil.permissoes())
        .unwrap_or_default();
    let loja = na_plataforma(async |_| Loja::find(loja_id).await)
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    match convites::reenviar(&loja, convite, |chave| usuarios::pode_editar(&permissoes, chave)).await? {
        Ok(()) => {}
        Err(RecusaDeReenvio::NaoEncontrado) => return Err(laravel::abort(404)),
        Err(RecusaDeReenvio::SemPermissao) => return Err(laravel::abort(403)),
        Err(RecusaDeReenvio::MuitoCedo) => {
            invalid!(convite => format!(
                "Aguarde {} minutos entre um envio e outro.",
                convites::INTERVALO_DE_REENVIO_EM_MINUTOS
            ))
        }
    }
    inertia::flash("aviso", "Convite reenviado.")?;
    Ok(redirect!(usuarios::index))
}

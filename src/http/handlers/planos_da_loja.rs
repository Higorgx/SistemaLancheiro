//! Troca do plano de uma loja pela equipe (H153 CA2): dono da plataforma ou financeiro, com motivo.

use laravel::auth::Authenticated;
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};

use crate::models::User;
use crate::plataforma::{self, Papel, assinaturas};

#[laravel::input]
pub struct TrocaDePlano {
    #[validate(required.message("Escolha o plano."))]
    plano_id: i64,
    #[validate(required.message("Diga o motivo."), max_length(300))]
    motivo: String,
}

impl ValidatesRequest for TrocaDePlano {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        plataforma::autorizar(request, &[Papel::Dono, Papel::Financeiro]).await
    }
}

pub async fn update(
    usuario: Authenticated<User>,
    Params(loja): Params<i64>,
    Valid(dados): Valid<TrocaDePlano>,
) -> laravel::Result<Redirect> {
    if let Err(motivo) = assinaturas::trocar_plano(usuario.id, loja, dados.plano_id, &dados.motivo).await? {
        invalid!(plano_id => motivo);
    }
    inertia::flash("aviso", "Plano trocado.")?;
    Ok(Redirect::to(format!("/plataforma/lojas/{loja}")))
}

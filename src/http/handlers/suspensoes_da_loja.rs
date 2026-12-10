//! Suspensão manual (H156): só o dono da plataforma, com o nome da loja digitado.

use laravel::auth::Authenticated;
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};

use crate::models::User;
use crate::plataforma::{self, Papel, acoes};

fn de_volta(loja: i64, aviso: &str) -> laravel::Result<Redirect> {
    inertia::flash("aviso", aviso.to_string())?;
    Ok(Redirect::to(format!("/plataforma/lojas/{loja}")))
}

#[laravel::input]
pub struct Suspensao {
    #[validate(required.message("Digite o nome da loja."))]
    nome: String,
    #[validate(required.message("Diga o motivo."), max_length(300))]
    motivo: String,
}

impl ValidatesRequest for Suspensao {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        plataforma::autorizar(request, &[Papel::Dono]).await
    }
}

pub async fn store(
    usuario: Authenticated<User>,
    Params(loja): Params<i64>,
    Valid(dados): Valid<Suspensao>,
) -> laravel::Result<Redirect> {
    if let Err(motivo) = acoes::suspender(usuario.id, loja, &dados.nome, &dados.motivo).await? {
        invalid!(nome => motivo);
    }
    de_volta(loja, "Loja suspensa.")
}

//! Extensão do teste grátis (H156): dono da plataforma ou financeiro, até 30 dias somados.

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
pub struct ExtensaoDeTeste {
    #[validate(
        min_value(1).message("Estenda de 1 a 30 dias."),
        max_value(30).message("Estenda de 1 a 30 dias.")
    )]
    dias: i64,
    #[validate(required.message("Diga o motivo."), max_length(300))]
    motivo: String,
}

impl ValidatesRequest for ExtensaoDeTeste {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        plataforma::autorizar(request, &[Papel::Dono, Papel::Financeiro]).await
    }
}

pub async fn store(
    usuario: Authenticated<User>,
    Params(loja): Params<i64>,
    Valid(dados): Valid<ExtensaoDeTeste>,
) -> laravel::Result<Redirect> {
    if let Err(motivo) = acoes::estender_teste(usuario.id, loja, dados.dias, &dados.motivo).await? {
        invalid!(dias => motivo);
    }
    de_volta(loja, "Teste estendido.")
}

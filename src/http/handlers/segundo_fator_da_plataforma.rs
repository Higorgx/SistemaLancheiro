//! Segundo fator da equipe da plataforma (H150): obrigatório para abrir o painel.

use laravel::auth::Authenticated;
use laravel::http::Request;
use laravel::inertia::Page;
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;

use crate::http::handlers::seguranca;
use crate::models::User;
use crate::plataforma;

#[laravel::input]
pub struct Codigo {
    #[validate(required.message("Informe o código do aplicativo."))]
    codigo: String,
}

impl ValidatesRequest for Codigo {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        let usuario = request.user::<User>().await?.ok_or_else(|| laravel::abort(401))?;
        plataforma::eh_administrador(usuario.id).await
    }
}

pub async fn edit(usuario: Authenticated<User>, session: Session) -> laravel::Result<Page> {
    plataforma::exigir_administrador(usuario.id).await?;
    seguranca::tela(&usuario, &session, "/plataforma/seguranca", true).await
}

pub async fn store(
    usuario: Authenticated<User>,
    session: Session,
    Valid(dados): Valid<Codigo>,
) -> laravel::Result<Redirect> {
    seguranca::confirmar(&usuario, &session, &dados.codigo).await?;
    Ok(redirect!(edit))
}

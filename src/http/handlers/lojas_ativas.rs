use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::acesso::{SESSAO_LOJA, lojas_do_usuario};
use crate::http::handlers::painel;
use crate::models::User;

pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    let lojas = lojas_do_usuario(usuario.id).await?;
    let administrador = crate::plataforma::eh_administrador(usuario.id).await?;

    Ok(inertia::render("Lojas/Escolher", props! { lojas, administrador }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct EscolherLoja {
    #[validate(required.message("Escolha uma loja."))]
    loja_id: i64,
}

/// Troca a loja ativa. Loja sem vínculo ativo responde 404, sem confirmar que ela existe.
pub async fn store(
    usuario: Authenticated<User>,
    session: Session,
    Valid(escolha): Valid<EscolherLoja>,
) -> laravel::Result<Redirect> {
    let lojas = lojas_do_usuario(usuario.id).await?;
    let Some(loja) = lojas.iter().find(|loja| loja.id == escolha.loja_id) else {
        laravel::abort!(404);
    };

    session.put(SESSAO_LOJA, escolha.loja_id);
    inertia::flash("aviso", format!("Loja trocada para {}.", loja.nome))?;

    Ok(redirect!(painel::index))
}

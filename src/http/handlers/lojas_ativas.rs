use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, props};
use laravel::prelude::*;

use crate::acesso::{SESSAO_LOJA, lojas_do_usuario};
use crate::http::handlers::lojas as lojas_novas;
use crate::http::handlers::painel;
use crate::models::User;
use crate::tenant::na_plataforma;

/// Quem nunca teve loja (acabou de se cadastrar) vai direto aos dados da loja. Quem foi desligado
/// de todas fica na escolha vazia, sem ser empurrado a abrir uma loja.
pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Response> {
    let lojas = lojas_do_usuario(usuario.id).await?;
    let administrador = crate::plataforma::eh_administrador(usuario.id).await?;
    if lojas.is_empty() && !administrador && nunca_teve_loja(usuario.id).await? {
        return Ok(redirect!(lojas_novas::create).into_response());
    }

    Ok(inertia::render("Lojas/Escolher", props! { lojas, administrador }).into_response())
}

async fn nunca_teve_loja(usuario_id: u64) -> laravel::Result<bool> {
    let usuario_id = usuario_id as i64;
    let teve = na_plataforma(async |tx| {
        db::query!(
            tx,
            "SELECT EXISTS (SELECT 1 FROM vinculos_loja_usuario WHERE usuario_id = {usuario_id})"
        )
        .scalar::<bool>()
        .await
    })
    .await?;
    Ok(!teve.unwrap_or(false))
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

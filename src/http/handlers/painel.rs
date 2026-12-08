use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};

use crate::acesso::loja_ativa;
use crate::models::User;
use crate::tenant::em_loja;

#[laravel::auth::page(home)]
pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    let usuario_id = usuario.id as i64;
    let perfil = em_loja(loja_ativa()?, async |tx| {
        db::query!(
            tx,
            "SELECT p.nome FROM vinculos_loja_usuario v JOIN perfis p ON p.id = v.perfil_id
             WHERE v.usuario_id = {usuario_id}"
        )
        .scalar::<String>()
        .await
    })
    .await?;

    Ok(inertia::render("Painel/Index", props! { perfil }))
}

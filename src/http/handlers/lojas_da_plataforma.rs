use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::Params;

use crate::models::User;
use crate::plataforma;

/// Lojas de toda a plataforma com a saúde tirada do retrato de uso (H150, H151).
pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    plataforma::exigir_administrador(usuario.id).await?;
    let lojas = plataforma::lojas(None).await?;
    Ok(inertia::render("Plataforma/Lojas", props! { lojas }))
}

/// Ficha da loja (H151 CA3).
pub async fn show(usuario: Authenticated<User>, Params(loja): Params<i64>) -> laravel::Result<Page> {
    plataforma::exigir_administrador(usuario.id).await?;
    let ficha = plataforma::ficha(loja).await?;
    Ok(inertia::render("Plataforma/Loja", props! { ficha }))
}

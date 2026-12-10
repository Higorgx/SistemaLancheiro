use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};

use crate::models::User;
use crate::plataforma;

/// Lojas de toda a plataforma, para a equipe (H150; a H151 acrescenta uso e ficha).
pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    plataforma::exigir_administrador(usuario.id).await?;
    let lojas = plataforma::lojas().await?;
    Ok(inertia::render("Plataforma/Lojas", props! { lojas }))
}

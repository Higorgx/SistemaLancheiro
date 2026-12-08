use laravel::auth::Authenticated;
use laravel::inertia::{self, Page};

use crate::acesso::exigir_quem_vende;
use crate::models::User;

pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    exigir_quem_vende(usuario.id).await?;
    Ok(inertia::render("PDV/Index", ()))
}

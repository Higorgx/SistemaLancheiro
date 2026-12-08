use laravel::auth::Authenticated;
use laravel::inertia::{self, Page};

use crate::acesso::exigir;
use crate::models::User;
use crate::permissoes::Permissao;

pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::VendasCriar).await?;
    Ok(inertia::render("PDV/Index", ()))
}

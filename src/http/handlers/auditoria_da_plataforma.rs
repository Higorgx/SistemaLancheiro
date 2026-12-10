use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};

use crate::models::User;
use crate::plataforma::{self, Papel};

/// Auditoria da plataforma (H150): toda ação da equipe, só para o dono da plataforma.
pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    plataforma::exigir(usuario.id, &[Papel::Dono]).await?;
    let registros = plataforma::auditoria(None, 300).await?;
    Ok(inertia::render("Plataforma/Auditoria", props! { registros }))
}

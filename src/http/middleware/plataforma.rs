use laravel::auth::Authenticated;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::http::handlers::segundo_fator_da_plataforma;
use crate::models::User;

/// Rotas do painel da plataforma (H150): só a equipe ativa, e só com o segundo fator ligado.
#[middleware]
pub async fn exigir_plataforma(
    usuario: Authenticated<User>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    crate::plataforma::exigir_administrador(usuario.id).await?;
    if crate::segundo_fator::do_usuario(usuario.id).await?.is_none() {
        return Ok(redirect!(segundo_fator_da_plataforma::edit).into_response());
    }
    Ok(next.run(request).await)
}

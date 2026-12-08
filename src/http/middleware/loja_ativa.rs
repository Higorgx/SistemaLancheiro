use laravel::auth::Authenticated;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::acesso::{SESSAO_LOJA, definir_loja_ativa, lojas_do_usuario};
use crate::http::handlers::lojas_ativas;
use crate::models::User;

/// Rotas de loja: confere a cada requisição que a loja da sessão tem vínculo ativo com o usuário.
#[middleware]
pub async fn exigir_loja(
    usuario: Authenticated<User>,
    session: Session,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    let escolhida: Option<i64> = session.get(SESSAO_LOJA);
    let lojas = lojas_do_usuario(usuario.id).await?;

    let Some(loja) = escolhida.and_then(|id| lojas.iter().find(|loja| loja.id == id)) else {
        session.forget(SESSAO_LOJA);
        // Rotas JSON (sincronização) não seguem redirecionamento: recusam.
        if request.wants_json() {
            return Err(laravel::abort(409));
        }
        return Ok(redirect!(lojas_ativas::index).into_response());
    };

    definir_loja_ativa(loja);

    Ok(next.run(request).await)
}

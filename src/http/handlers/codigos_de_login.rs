//! Segunda etapa do login de quem ativou o segundo fator (H25 CA2).

use laravel::auth::Auth;
use laravel::inertia;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::invalid;

use crate::http::handlers::sessions::{self, SESSAO_LOGIN_PENDENTE};
use crate::models::User;
use crate::segundo_fator;
use crate::tenant::na_plataforma;

/// Tempo para digitar o código depois da senha.
const VALIDADE_EM_SEGUNDOS: i64 = 5 * 60;

#[laravel::input]
#[validate(anyone)]
pub struct Codigo {
    #[validate(required.message("Informe o código do aplicativo."))]
    codigo: String,
}

fn pendente(session: &Session) -> Option<u64> {
    let (usuario, desde): (u64, i64) = session.get(SESSAO_LOGIN_PENDENTE)?;
    (laravel::time::Timestamp::now().as_second() - desde <= VALIDADE_EM_SEGUNDOS).then_some(usuario)
}

pub async fn create(session: Session) -> laravel::Result<Response> {
    if pendente(&session).is_none() {
        return Ok(redirect!(sessions::create).into_response());
    }
    Ok(inertia::render("Auth/Codigo", ()).into_response())
}

/// Até 5 códigos errados por minuto para a mesma pessoa.
pub async fn store(auth: Auth<User>, session: Session, Valid(dados): Valid<Codigo>) -> laravel::Result<Redirect> {
    let Some(usuario_id) = pendente(&session) else {
        return Ok(redirect!(sessions::create));
    };
    let limite = Limit::per_minute(5);
    let chave = format!("codigo:{usuario_id}");
    rate_limit::check(&chave, limite).await??;

    let Some((segredo, ultimo)) = segundo_fator::do_usuario(usuario_id).await? else {
        return Ok(redirect!(sessions::create));
    };
    let Some(passo) = segundo_fator::conferir(&segredo, &dados.codigo, ultimo) else {
        rate_limit::hit(&chave, limite).await?;
        invalid!(codigo => "Código errado ou vencido. Confira o aplicativo e tente de novo.");
    };

    rate_limit::clear(&chave).await?;
    segundo_fator::registrar_passo(usuario_id, passo).await?;
    session.forget(SESSAO_LOGIN_PENDENTE);
    let usuario = na_plataforma(async |_| User::find(usuario_id).await)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    sessions::entrar(&auth, &session, &usuario).await
}

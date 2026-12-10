//! Segunda etapa do login de quem ativou o segundo fator (H25 CA2).

use laravel::auth::Auth;
use laravel::cookie::Cookie;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::invalid;

use crate::http::handlers::codigos_por_email::{self, SESSAO_CODIGO_POR_EMAIL};
use crate::http::handlers::sessions::{self, SESSAO_LOGIN_PENDENTE};
use crate::models::User;
use crate::segundo_fator;
use crate::tenant::na_plataforma;

/// Tempo para digitar o código depois da senha.
pub const VALIDADE_EM_SEGUNDOS: i64 = 5 * 60;

#[laravel::input]
#[validate(anyone)]
pub struct Codigo {
    #[validate(required.message("Informe o código do aplicativo ou do e-mail."))]
    codigo: String,
    /// "Lembrar deste aparelho por 30 dias": daqui em diante, só a senha neste aparelho.
    #[serde(default)]
    lembrar_aparelho: bool,
}

pub fn pendente(session: &Session) -> Option<u64> {
    let (usuario, desde): (u64, i64) = session.get(SESSAO_LOGIN_PENDENTE)?;
    (laravel::time::Timestamp::now().as_second() - desde <= VALIDADE_EM_SEGUNDOS).then_some(usuario)
}

pub async fn create(session: Session) -> laravel::Result<Response> {
    let Some(usuario_id) = pendente(&session) else {
        return Ok(redirect!(sessions::create).into_response());
    };
    let pode_lembrar = !crate::plataforma::eh_administrador(usuario_id).await?;
    Ok(inertia::render("Auth/Codigo", props! { pode_lembrar }).into_response())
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
    if let Some(passo) = segundo_fator::conferir(&segredo, &dados.codigo, ultimo) {
        segundo_fator::registrar_passo(usuario_id, passo).await?;
    } else if codigos_por_email::confere(&session, usuario_id, &dados.codigo) {
        inertia::flash(
            "aviso",
            "Você entrou com o código do e-mail. Se perdeu o aplicativo, ligue o segundo fator de novo em Segurança.",
        )?;
    } else {
        rate_limit::hit(&chave, limite).await?;
        invalid!(codigo => "Código errado ou vencido. Confira o aplicativo ou o e-mail e tente de novo.");
    }

    rate_limit::clear(&chave).await?;
    session.forget(SESSAO_LOGIN_PENDENTE);
    session.forget(SESSAO_CODIGO_POR_EMAIL);
    let usuario = na_plataforma(async |_| User::find(usuario_id).await)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let entrou = sessions::entrar(&auth, &session, &usuario).await?;
    // A equipe da plataforma não deixa aparelho lembrado: lá o código é sempre obrigatório (D-105).
    if dados.lembrar_aparelho
        && !crate::plataforma::eh_administrador(usuario_id).await?
        && let Some(valor) = segundo_fator::lembrar_aparelho(usuario_id, &segredo)
    {
        return Ok(entrou.with_cookie(
            Cookie::new(segundo_fator::COOKIE_APARELHO, valor).max_age(segundo_fator::DIAS_DO_APARELHO.days()),
        ));
    }
    Ok(entrou)
}

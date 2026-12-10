use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::acesso::{SESSAO_LOJA, lojas_do_usuario};
use crate::http::handlers::{codigos_de_login, lojas_ativas, painel};
use crate::models::User;
use crate::segundo_fator;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(
        required.message("Informe o e-mail."),
        email.message("Informe um e-mail válido.")
    )]
    email: String,
    #[validate(required.message("Informe a senha."))]
    password: Password,
}

#[laravel::auth::page(login)]
pub async fn create() -> Page {
    inertia::render("Auth/Login", ())
}

/// Até 5 falhas por minuto para o mesmo e-mail e IP; a sexta tentativa recebe 429 (RNF-12).
pub async fn store(auth: Auth<User>, session: Session, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let limite = Limit::per_minute(5);
    let chave = format!("login:{}|{}", login.email, login.request().ip());

    rate_limit::check(&chave, limite).await??;

    let Some(usuario) = auth
        .validate(&login.email, &login.password)
        .await?
        .filter(|usuario| !usuario.tecnico)
    else {
        rate_limit::hit(&chave, limite).await?;
        invalid!(email => "E-mail ou senha incorretos.");
    };

    rate_limit::clear(&chave).await?;

    // Com segundo fator ativo, a senha certa só leva ao pedido do código (H25 CA2).
    if segundo_fator::do_usuario(usuario.id).await?.is_some() {
        session.put(
            SESSAO_LOGIN_PENDENTE,
            (usuario.id, laravel::time::Timestamp::now().as_second()),
        );
        return Ok(redirect!(codigos_de_login::create));
    }

    entrar(&auth, &session, &usuario).await
}

/// Sessão aberta: loja única já fica ativa; com várias, a pessoa escolhe.
pub async fn entrar(auth: &Auth<User>, session: &Session, usuario: &User) -> laravel::Result<Redirect> {
    auth.login(usuario).await?;

    let lojas = lojas_do_usuario(usuario.id).await?;
    if let [unica] = lojas.as_slice() {
        session.put(SESSAO_LOJA, unica.id);
        return Ok(Redirect::intended(painel::index, ()));
    }

    Ok(redirect!(lojas_ativas::index))
}

/// Quem passou pela senha e ainda deve o código: (id da pessoa, quando passou).
pub const SESSAO_LOGIN_PENDENTE: &str = "login_pendente";

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();

    Ok(redirect!(create))
}

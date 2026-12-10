//! Aceite do convite pelo link do e-mail (H20 CA2, CA3). Rota pública: quem aceita pode não ter conta.

use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::acesso::SESSAO_LOJA;
use crate::convites::{self, Recusa};
use crate::http::handlers::sessions::SESSAO_LOGIN_PENDENTE;
use crate::http::handlers::{codigos_de_login, painel};
use crate::models::User;
use crate::segundo_fator;

#[laravel::input]
#[validate(anyone)]
pub struct Aceite {
    #[validate(max_length(120).message("Use no máximo 120 caracteres."))]
    nome: Option<String>,
    #[validate(
        required.message("Informe a senha."),
        min_length(8).message("A senha precisa de pelo menos 8 caracteres."),
        max_length(128).message("Use no máximo 128 caracteres.")
    )]
    password: Password,
}

pub async fn show(Params((loja, segredo)): Params<(String, String)>) -> laravel::Result<Page> {
    let (convite, recusa) = match convites::abrir(&loja, &segredo).await? {
        Ok(convite) => (Some(convite), None),
        Err(recusa) => (None, Some(recusa.mensagem())),
    };
    Ok(inertia::render("Convites/Aceitar", props! { convite, recusa }))
}

/// Até 5 tentativas por minuto por IP: segura quem tenta adivinhar a senha de uma conta existente.
pub async fn store(
    auth: Auth<User>,
    session: Session,
    Params((loja, segredo)): Params<(String, String)>,
    aceite: ValidRequest<Aceite>,
) -> laravel::Result<Redirect> {
    let limite = Limit::per_minute(5);
    let chave = format!("convite:{}", aceite.request().ip());
    rate_limit::check(&chave, limite).await??;

    let convite = match convites::abrir(&loja, &segredo).await? {
        Ok(convite) => convite,
        Err(recusa) => recusar(recusa)?,
    };

    let usuario = if convite.tem_conta {
        // Quem já tem conta prova que é dono do e-mail com a senha dela (H21).
        let Some(usuario) = auth.validate(&convite.email, &aceite.password).await? else {
            rate_limit::hit(&chave, limite).await?;
            invalid!(password => "Senha incorreta para esta conta.");
        };
        usuario
    } else {
        let Some(nome) = aceite.nome.as_deref().map(str::trim).filter(|nome| !nome.is_empty()) else {
            invalid!(nome => "Informe seu nome.");
        };
        convites::criar_conta(nome, &convite.email, &aceite.password).await?
    };

    if let Err(recusa) = convites::aceitar(&convite, &usuario).await? {
        recusar(recusa)?;
    }

    rate_limit::clear(&chave).await?;
    inertia::flash("aviso", format!("Bem-vindo à {}.", convite.loja))?;
    // Conta com segundo fator: a senha do aceite vale como a do login, e o código ainda é pedido.
    if segundo_fator::do_usuario(usuario.id).await?.is_some() {
        session.put(
            SESSAO_LOGIN_PENDENTE,
            (usuario.id, laravel::time::Timestamp::now().as_second()),
        );
        return Ok(redirect!(codigos_de_login::create));
    }
    auth.login(&usuario).await?;
    session.put(SESSAO_LOJA, convite.loja_id);
    Ok(redirect!(painel::index))
}

fn recusar<T>(recusa: Recusa) -> laravel::Result<T> {
    invalid!(convite => recusa.mensagem());
}

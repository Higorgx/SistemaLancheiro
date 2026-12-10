use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::http::handlers::lojas as lojas_novas;
use crate::lojas;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct NovoCadastro {
    #[validate(required.message("Informe seu nome."), max_length(120).message("Use no máximo 120 caracteres."))]
    nome: String,
    #[transform(lowercase)]
    #[validate(
        required.message("Informe o e-mail."),
        email.message("Informe um e-mail válido."),
        max_length(255).message("Use no máximo 255 caracteres.")
    )]
    email: String,
    #[validate(
        required.message("Crie uma senha."),
        min_length(8).message("A senha precisa de pelo menos 8 caracteres."),
        max_length(128).message("Use no máximo 128 caracteres.")
    )]
    password: Password,
}

pub async fn create() -> Page {
    inertia::render("Cadastro/Create", ())
}

/// Cria a conta e entra com a pessoa; os dados da loja vêm em seguida, obrigatórios, em `/lojas/nova`
/// (RF-01, UC-01; pedido do usuário, 2026-12-10).
/// Até 5 cadastros por minuto por IP: segura quem testa e-mails em massa ou cria lojas em série.
pub async fn store(auth: Auth<User>, novo: ValidRequest<NovoCadastro>) -> laravel::Result<Redirect> {
    let limite = Limit::per_minute(5);
    let chave = format!("cadastro:{}", novo.request().ip());
    rate_limit::check(&chave, limite).await??;
    rate_limit::hit(&chave, limite).await?;
    let Some(usuario) = lojas::criar_conta(&novo.nome, &novo.email, &novo.password).await? else {
        invalid!(email => "Este e-mail já tem conta. Entre com ele ou use outro.");
    };
    auth.login(&usuario).await?;

    Ok(redirect!(lojas_novas::create))
}

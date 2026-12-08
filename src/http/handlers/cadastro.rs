use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::acesso::SESSAO_LOJA;
use crate::http::handlers::painel;
use crate::lojas::{self, Cadastro, NovaLoja};
use crate::models::{Modelo, User};

#[laravel::input]
#[validate(anyone)]
pub struct NovoCadastro {
    #[validate(required.message("Informe seu nome."), max_length(120))]
    nome: String,
    #[transform(lowercase)]
    #[validate(
        required.message("Informe o e-mail."),
        email.message("Informe um e-mail válido."),
        max_length(255)
    )]
    email: String,
    #[validate(
        required.message("Crie uma senha."),
        min_length(8).message("A senha precisa de pelo menos 8 caracteres.")
    )]
    password: Password,
    #[validate(required.message("Informe o nome da loja."), max_length(120))]
    loja: String,
    modelo: Modelo,
}

pub async fn create() -> Page {
    inertia::render("Cadastro/Create", ())
}

/// Cria a conta e a loja, entra com a pessoa e abre o painel da loja nova (RF-01, UC-01).
pub async fn store(auth: Auth<User>, session: Session, Valid(novo): Valid<NovoCadastro>) -> laravel::Result<Redirect> {
    let cadastro = lojas::criar(NovaLoja {
        nome_pessoa: &novo.nome,
        email: &novo.email,
        senha: &novo.password,
        nome_loja: &novo.loja,
        modelo: novo.modelo,
    })
    .await?;

    let Cadastro::Criada { usuario, loja } = cadastro else {
        invalid!(email => "Este e-mail já tem conta. Entre com ele ou use outro.");
    };

    auth.login(&usuario).await?;
    session.put(SESSAO_LOJA, loja.id);

    Ok(redirect!(painel::index))
}

use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::acesso::SESSAO_LOJA;
use crate::http::handlers::enderecos_da_loja::{self, EnderecoDaLoja};
use crate::http::handlers::painel;
use crate::lojas::{self, Cadastro, NovaLoja};
use crate::models::{Modelo, User};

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
    #[validate(required.message("Informe o nome da loja."), max_length(120).message("Use no máximo 120 caracteres."))]
    loja: String,
    modelo: Modelo,
    endereco: EnderecoDaLoja,
}

pub async fn create() -> Page {
    inertia::render("Cadastro/Create", ())
}

/// Cria a conta e a loja, entra com a pessoa e abre o painel da loja nova (RF-01, UC-01).
/// Até 5 cadastros por minuto por IP: segura quem testa e-mails em massa ou cria lojas em série.
pub async fn store(auth: Auth<User>, session: Session, novo: ValidRequest<NovoCadastro>) -> laravel::Result<Redirect> {
    let limite = Limit::per_minute(5);
    let chave = format!("cadastro:{}", novo.request().ip());
    rate_limit::check(&chave, limite).await??;
    rate_limit::hit(&chave, limite).await?;
    if let Some((campo, mensagem)) = novo.endereco.conferir() {
        invalid!(format!("endereco.{campo}") => mensagem);
    }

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

    enderecos_da_loja::guardar(loja.id, &novo.endereco).await?;
    auth.login(&usuario).await?;
    session.put(SESSAO_LOJA, loja.id);

    Ok(redirect!(painel::index))
}

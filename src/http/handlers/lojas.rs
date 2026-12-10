//! Loja nova para quem já tem conta (C-007, D-28). `/cadastro` continua só para visitante.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::acesso::{SESSAO_LOJA, lojas_do_usuario};
use crate::http::handlers::enderecos_da_loja::{self, EnderecoDaLoja};
use crate::http::handlers::painel;
use crate::lojas;
use crate::models::{Modelo, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NovaLoja {
    #[validate(required.message("Informe o nome da loja."), max_length(120).message("Use no máximo 120 caracteres."))]
    loja: String,
    modelo: Modelo,
    endereco: EnderecoDaLoja,
}

/// Sem loja nenhuma, é o primeiro acesso depois do cadastro: a tela pede os dados da loja.
pub async fn create(usuario: Authenticated<User>) -> laravel::Result<Page> {
    let primeira = lojas_do_usuario(usuario.id).await?.is_empty();
    Ok(inertia::render("Lojas/Create", props! { primeira }))
}

/// Cria a loja com a pessoa da sessão como proprietária e abre o painel dela.
/// Até 5 lojas por minuto por pessoa, como no cadastro.
pub async fn store(
    usuario: Authenticated<User>,
    session: Session,
    nova: ValidRequest<NovaLoja>,
) -> laravel::Result<Redirect> {
    let limite = Limit::per_minute(5);
    let chave = format!("loja-nova:{}", usuario.id);
    rate_limit::check(&chave, limite).await??;
    rate_limit::hit(&chave, limite).await?;
    if let Some((campo, mensagem)) = nova.endereco.conferir() {
        invalid!(format!("endereco.{campo}") => mensagem);
    }

    let loja = lojas::criar_para(&usuario, nova.loja.trim(), nova.modelo).await?;
    enderecos_da_loja::guardar(loja.id, &nova.endereco).await?;
    session.put(SESSAO_LOJA, loja.id);
    inertia::flash("aviso", format!("Loja {} criada.", loja.nome))?;

    Ok(redirect!(painel::index))
}

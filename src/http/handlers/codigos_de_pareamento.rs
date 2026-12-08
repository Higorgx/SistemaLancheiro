//! O gerente gera o código de pareamento do agente de impressão (H44 CA1). O código aparece uma vez.

use laravel::auth::Authenticated;
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;

use crate::acesso::{autorizar, loja_ativa};
use crate::http::handlers::impressoras;
use crate::impressao;
use crate::models::User;
use crate::permissoes::Permissao;

#[laravel::input]
pub struct NovoAgente {
    #[validate(
        required.message("Dê um nome ao computador do agente, ex.: Caixa 1."),
        max_length(80).message("Use no máximo 80 caracteres.")
    )]
    nome: String,
}

impl ValidatesRequest for NovoAgente {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::Impressoras).await
    }
}

pub async fn store(usuario: Authenticated<User>, Valid(dados): Valid<NovoAgente>) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    let codigo = impressao::gerar_codigo_de_pareamento(loja, dados.nome.trim(), usuario.id as i64).await?;
    inertia::flash("codigo_pareamento", codigo)?;
    Ok(redirect!(impressoras::index))
}

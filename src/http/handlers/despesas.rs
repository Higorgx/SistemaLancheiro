//! Despesas da loja (H86, RF-20 CA4): categoria, valor e data. Lança quem tem `financeiro_lancar`;
//! a lista e o fluxo ficam na tela do fluxo de caixa.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::ValidatesRequest;

use crate::acesso::{autorizar, loja_ativa};
use crate::http::handlers::fluxos_de_caixa;
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[laravel::input]
pub struct NovaDespesa {
    #[validate(
        required.message("Informe a categoria."),
        max_length(40).message("Use no máximo 40 caracteres.")
    )]
    categoria: String,
    #[validate(max_length(120).message("Use no máximo 120 caracteres."))]
    descricao: Option<String>,
    #[validate(
        required.message("Informe o valor."),
        min_value(1).message("O valor precisa ser maior que zero.")
    )]
    valor_centavos: i64,
    #[validate(required.message("Informe a data."), date.message("Informe uma data válida."))]
    data: Date,
}

impl ValidatesRequest for NovaDespesa {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::FinanceiroLancar).await
    }
}

pub async fn store(usuario: Authenticated<User>, Valid(nova): Valid<NovaDespesa>) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    let (categoria, descricao) = (
        nova.categoria.trim().to_string(),
        nova.descricao.map(|texto| texto.trim().to_string()),
    );
    let (valor, data, usuario_id) = (nova.valor_centavos, nova.data.to_string(), usuario.id as i64);
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "INSERT INTO despesas (tenant_id, categoria, descricao, valor_centavos, data, usuario_id, created_at, updated_at)
             VALUES ({loja}, {categoria}, {descricao}, {valor}, {data}::date, {usuario_id}, now(), now())"
        )
        .insert()
        .await
    })
    .await?;
    inertia::flash("aviso", "Despesa lançada.")?;
    Ok(redirect!(fluxos_de_caixa::index))
}

//! Entregadores da loja (H68, RF-05 CA4). Proprietário e Gerente cadastram; desativado não recebe
//! pedido novo e continua nos antigos.

use laravel::db;
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;

use crate::acesso::{autorizar, loja_ativa};
use crate::http::handlers::configuracao_de_entrega;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[laravel::input]
pub struct DadosDoEntregador {
    #[validate(required.message("Informe o nome."), max_length(80).message("Use no máximo 80 caracteres."))]
    nome: String,
    #[validate(max_length(20).message("Use no máximo 20 caracteres."))]
    telefone: Option<String>,
    #[serde(default = "ativo")]
    ativo: bool,
}

fn ativo() -> bool {
    true
}

impl ValidatesRequest for DadosDoEntregador {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::VendedoresGerenciar).await
    }
}

pub async fn store(Valid(dados): Valid<DadosDoEntregador>) -> laravel::Result<Redirect> {
    let (nome, telefone) = (dados.nome.trim().to_string(), dados.telefone);
    let loja = loja_ativa()?;
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "INSERT INTO entregadores (tenant_id, nome, telefone, created_at, updated_at)
             VALUES ({loja}, {nome}, {telefone}, now(), now())"
        )
        .insert()
        .await
    })
    .await?;
    inertia::flash("aviso", "Entregador incluído.")?;
    Ok(redirect!(configuracao_de_entrega::edit))
}

pub async fn update(Params(id): Params<i64>, Valid(dados): Valid<DadosDoEntregador>) -> laravel::Result<Redirect> {
    let (nome, telefone, ativo) = (dados.nome.trim().to_string(), dados.telefone, dados.ativo);
    let loja = loja_ativa()?;
    let alterados = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE entregadores SET nome = {nome}, telefone = {telefone}, ativo = {ativo}, updated_at = now()
             WHERE id = {id}"
        )
        .update()
        .await
    })
    .await?;
    if alterados == 0 {
        return Err(laravel::abort(404));
    }
    inertia::flash("aviso", "Entregador salvo.")?;
    Ok(redirect!(configuracao_de_entrega::edit))
}

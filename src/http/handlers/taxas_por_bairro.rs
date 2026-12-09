//! Taxa por bairro (H67, RN-06): bairro fora da lista não recebe entrega.

use laravel::db;
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};

use crate::acesso::{autorizar, exigir, loja_ativa};
use crate::http::handlers::configuracao_de_entrega;
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;
use laravel::auth::Authenticated;

#[laravel::input]
pub struct DadosDoBairro {
    #[validate(required.message("Informe o bairro."), max_length(80).message("Use no máximo 80 caracteres."))]
    bairro: String,
    #[validate(min_value(0).message("A taxa não pode ser negativa."))]
    valor_centavos: i32,
}

impl ValidatesRequest for DadosDoBairro {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::Configuracao).await
    }
}

pub async fn store(Valid(dados): Valid<DadosDoBairro>) -> laravel::Result<Redirect> {
    let (bairro, valor) = (dados.bairro.trim().to_string(), dados.valor_centavos);
    let loja = loja_ativa()?;
    let gravado = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "INSERT INTO taxas_por_bairro (tenant_id, bairro, valor_centavos, created_at, updated_at)
             VALUES ({loja}, {bairro}, {valor}, now(), now())"
        )
        .insert()
        .await
    })
    .await;
    match gravado {
        Err(erro) if db::is_unique_violation(&erro) => invalid!(bairro => "Esse bairro já tem taxa."),
        resultado => resultado?,
    };
    inertia::flash("aviso", "Bairro incluído.")?;
    Ok(redirect!(configuracao_de_entrega::edit))
}

pub async fn destroy(usuario: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    exigir(usuario.id, Permissao::Configuracao).await?;
    let loja = loja_ativa()?;
    em_loja(loja, async |tx| {
        db::query!(tx, "DELETE FROM taxas_por_bairro WHERE id = {id}")
            .delete()
            .await
    })
    .await?;
    inertia::flash("aviso", "Bairro removido.")?;
    Ok(redirect!(configuracao_de_entrega::edit))
}

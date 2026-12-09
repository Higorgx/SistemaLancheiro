//! Faixas de distância (H67, RN-06): a taxa é a da menor faixa que cobre a distância; além da
//! maior faixa, a loja não entrega.

use laravel::auth::Authenticated;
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

#[laravel::input]
pub struct DadosDaFaixa {
    #[validate(min_value(1).message("Informe a distância em metros."), max_value(100000).message("Use até 100 km."))]
    ate_metros: i32,
    #[validate(min_value(0).message("A taxa não pode ser negativa."))]
    valor_centavos: i32,
}

impl ValidatesRequest for DadosDaFaixa {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::Configuracao).await
    }
}

pub async fn store(Valid(dados): Valid<DadosDaFaixa>) -> laravel::Result<Redirect> {
    let (ate, valor) = (dados.ate_metros, dados.valor_centavos);
    let loja = loja_ativa()?;
    let gravado = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "INSERT INTO faixas_de_distancia (tenant_id, ate_metros, valor_centavos, created_at, updated_at)
             VALUES ({loja}, {ate}, {valor}, now(), now())"
        )
        .insert()
        .await
    })
    .await;
    match gravado {
        Err(erro) if db::is_unique_violation(&erro) => invalid!(ate_metros => "Já existe faixa com essa distância."),
        resultado => resultado?,
    };
    inertia::flash("aviso", "Faixa incluída.")?;
    Ok(redirect!(configuracao_de_entrega::edit))
}

pub async fn destroy(usuario: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    exigir(usuario.id, Permissao::Configuracao).await?;
    let loja = loja_ativa()?;
    em_loja(loja, async |tx| {
        db::query!(tx, "DELETE FROM faixas_de_distancia WHERE id = {id}")
            .delete()
            .await
    })
    .await?;
    inertia::flash("aviso", "Faixa removida.")?;
    Ok(redirect!(configuracao_de_entrega::edit))
}

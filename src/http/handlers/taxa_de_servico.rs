//! Taxa de serviço da mesa (H125 CA1): o dono liga e escolhe a porcentagem; zero desliga. Vale para
//! os pedidos lançados depois.

use laravel::db;
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;

use crate::acesso::{autorizar, loja_ativa};
use crate::http::handlers::configuracoes;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[laravel::input]
pub struct TaxaDeServico {
    #[validate(
        min_value(0.0).message("Use de 0% a 30%."),
        max_value(30.0).message("Use de 0% a 30%.")
    )]
    percentual: f64,
}

impl ValidatesRequest for TaxaDeServico {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::Configuracao).await
    }
}

pub async fn update(Valid(taxa): Valid<TaxaDeServico>) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    let percentual = (taxa.percentual * 100.0).round() / 100.0;
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE configuracoes_loja SET taxa_de_servico_percentual = {percentual}, updated_at = now()"
        )
        .update()
        .await
    })
    .await?;
    inertia::flash(
        "aviso",
        if percentual > 0.0 {
            "Taxa de serviço salva."
        } else {
            "Taxa de serviço desligada."
        },
    )?;
    Ok(redirect!(configuracoes::edit))
}

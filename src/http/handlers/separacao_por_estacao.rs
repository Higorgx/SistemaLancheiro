//! Liga e desliga a comanda separada por estação (H43, RF-07 CA1). Começa desligada.

use laravel::db;
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};

use crate::acesso::{autorizar, loja_ativa};
use crate::http::handlers::impressoras;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[laravel::input]
pub struct Separacao {
    separar: bool,
}

impl ValidatesRequest for Separacao {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::Impressoras).await
    }
}

pub async fn update(Valid(dados): Valid<Separacao>) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    let separar = dados.separar;
    let sem_padrao = em_loja(loja, async |tx| {
        let tem_padrao = db::query!(tx, "SELECT EXISTS (SELECT 1 FROM estacoes WHERE padrao)")
            .scalar::<bool>()
            .await?
            .unwrap_or(false);
        if separar && !tem_padrao {
            return Ok(true);
        }
        db::query!(
            tx,
            "UPDATE configuracoes_loja SET separar_por_estacao = {separar}, updated_at = now()"
        )
        .update()
        .await?;
        Ok(false)
    })
    .await?;
    if sem_padrao {
        invalid!(separar => "Cadastre uma estação antes de ligar a separação.");
    }
    inertia::flash(
        "aviso",
        if separar {
            "Comanda separada por estação."
        } else {
            "Comanda única para a cozinha."
        },
    )?;
    Ok(redirect!(impressoras::index))
}

//! Comanda de uma pessoa identificada na mesa (H72, RF-16 CA3). A mesa precisa estar aberta.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};

use crate::acesso::{autorizar, loja_ativa};
use crate::http::handlers::mesas;
use crate::mesas::exigir_modulo;
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[laravel::input]
pub struct NovaComanda {
    #[validate(required.message("Informe quem é a pessoa."), max_length(40).message("Use no máximo 40 caracteres."))]
    pessoa: String,
}

impl ValidatesRequest for NovaComanda {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::VendasCriar).await
    }
}

pub async fn store(
    usuario: Authenticated<User>,
    Params(mesa): Params<i64>,
    Valid(dados): Valid<NovaComanda>,
) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    exigir_modulo(loja).await?;
    let (pessoa, quem) = (dados.pessoa.trim().to_string(), usuario.id as i64);
    let criada = em_loja(loja, async |tx| {
        let aberta = db::query!(
            tx,
            "SELECT count(*) FROM comandas WHERE mesa_id = {mesa} AND pessoa IS NULL AND fechada_em IS NULL"
        )
        .scalar::<i64>()
        .await?
        .unwrap_or_default();
        if aberta == 0 {
            return Ok(false);
        }
        db::query!(
            tx,
            "INSERT INTO comandas (tenant_id, mesa_id, pessoa, aberta_por, created_at, updated_at)
             VALUES ({loja}, {mesa}, {pessoa}, {quem}, now(), now())"
        )
        .insert()
        .await?;
        Ok(true)
    })
    .await?;
    if !criada {
        invalid!(pessoa => "Abra a mesa antes de separar a comanda.");
    }
    inertia::flash("aviso", "Comanda criada.")?;
    Ok(redirect!(mesas::show, mesa))
}

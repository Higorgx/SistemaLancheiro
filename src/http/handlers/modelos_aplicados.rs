//! Reaplicar um modelo pronto na loja (RF-01 CA3, H17). Só o Proprietário (RN-14).

use laravel::db;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;

use crate::acesso::{autorizar, loja_ativa};
use crate::http::handlers::configuracoes;
use crate::models::Modelo;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[laravel::input]
pub struct AplicarModelo {
    modelo: Modelo,
}

impl ValidatesRequest for AplicarModelo {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::Configuracao).await
    }
}

/// Reaplicar um modelo troca o modelo e os módulos; perfis e o resto da loja não mudam (H17 CA2).
pub async fn store(Valid(dados): Valid<AplicarModelo>) -> laravel::Result<Redirect> {
    let modelo = serde_json::to_value(dados.modelo)?;
    let modelo = modelo.as_str().unwrap_or_default().to_string();
    let modulos = serde_json::to_string(&dados.modelo.modulos())?;
    let loja = loja_ativa()?;
    let alteradas = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE configuracoes_loja SET modelo = {modelo}, modulos = CAST({modulos} AS jsonb), updated_at = now()
             WHERE tenant_id = {loja}"
        )
        .update()
        .await
    })
    .await?;
    if alteradas == 0 {
        return Err(laravel::abort(404));
    }

    inertia::flash("aviso", "Modelo aplicado. Os módulos voltaram ao padrão dele.")?;
    Ok(redirect!(configuracoes::edit))
}

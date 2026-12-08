//! Reaplicar um modelo pronto na loja (RF-01 CA3, H17). Só o Proprietário (RN-14).

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia;
use laravel::prelude::*;

use crate::acesso::{exigir_proprietario, loja_ativa};
use crate::http::handlers::configuracoes;
use crate::models::{Modelo, User};
use crate::tenant::em_loja;

#[laravel::input]
#[validate(authenticated)]
pub struct AplicarModelo {
    modelo: Modelo,
}

/// Reaplicar um modelo troca o modelo e os módulos; perfis e o resto da loja não mudam (H17 CA2).
pub async fn store(usuario: Authenticated<User>, Valid(dados): Valid<AplicarModelo>) -> laravel::Result<Redirect> {
    exigir_proprietario(usuario.id).await?;
    let modelo = serde_json::to_value(dados.modelo)?;
    let modelo = modelo.as_str().unwrap_or_default().to_string();
    let modulos = serde_json::to_string(&dados.modelo.modulos())?;
    em_loja(loja_ativa()?, async |tx| {
        db::query!(
            tx,
            "UPDATE configuracoes_loja SET modelo = {modelo}, modulos = CAST({modulos} AS jsonb), updated_at = now()"
        )
        .update()
        .await
    })
    .await?;

    inertia::flash("aviso", "Modelo aplicado. Os módulos voltaram ao padrão dele.")?;
    Ok(redirect!(configuracoes::edit))
}

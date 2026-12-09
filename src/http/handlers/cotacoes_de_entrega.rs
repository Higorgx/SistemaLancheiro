//! Taxa de entrega calculada para o cliente antes de confirmar (H67 CA2, CA3).

use laravel::prelude::*;
use serde_json::json;

use crate::cardapio::loja_publicada;
use crate::entrega::{Destino, taxa};
use crate::tenant::em_loja;

#[laravel::query]
pub struct Onde {
    bairro: Option<String>,
    latitude: Option<f64>,
    longitude: Option<f64>,
}

pub async fn show(Params(loja): Params<String>, Query(onde): Query<Onde>) -> laravel::Result<Response> {
    let loja = loja_publicada(&loja).await?.ok_or_else(|| laravel::abort(404))?;
    let destino = Destino {
        bairro: onde.bairro,
        latitude: onde.latitude,
        longitude: onde.longitude,
    };
    Ok(match em_loja(loja.id, async |tx| taxa(tx, &destino).await).await? {
        Ok(taxa) => Json(json!({ "taxa_centavos": taxa })).into_response(),
        Err(motivo) => (
            laravel::http::StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({ "motivo": motivo })),
        )
            .into_response(),
    })
}

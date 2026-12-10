//! Taxa e tempo de entrega calculados para o cliente antes de confirmar (H67 CA2, CA3).

use laravel::prelude::*;
use serde_json::json;

use crate::cardapio::loja_publicada;
use crate::entrega::{Destino, estimativa, taxa};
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
    let coordenadas = destino.latitude.zip(destino.longitude);
    let cotacao = em_loja(loja.id, async |tx| {
        Ok(match taxa(tx, &destino).await? {
            Ok(taxa) => estimativa(tx, "entrega", coordenadas)
                .await?
                .map(|(minimo, maximo)| json!({ "taxa_centavos": taxa, "minutos": [minimo, maximo] })),
            Err(motivo) => Err(motivo),
        })
    })
    .await?;
    Ok(match cotacao {
        Ok(cotacao) => Json(cotacao).into_response(),
        Err(motivo) => (
            laravel::http::StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({ "motivo": motivo })),
        )
            .into_response(),
    })
}

//! Cardápio digital aberto ao cliente, sem login (H64, RF-15 CA1, CA2), com a regra de entrega da
//! loja para o cliente ver a taxa antes de confirmar (H67).

use laravel::db;
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use serde_json::json;

use crate::cardapio::{catalogo_publico, loja_publicada};
use crate::tenant::em_loja;

pub async fn show(Params(loja): Params<String>) -> laravel::Result<Page> {
    let loja = loja_publicada(&loja).await?.ok_or_else(|| laravel::abort(404))?;
    let catalogo = catalogo_publico(loja.id).await?;
    let (regra, tempo, bairros) = em_loja(loja.id, async |tx| {
        let (regra, tempo) = db::query!(
            tx,
            "SELECT regra_de_entrega, tempo_estimado_minutos FROM configuracoes_loja"
        )
        .select_as::<(Option<String>, i32)>()
        .await?
        .into_iter()
        .next()
        .unwrap_or((None, 40));
        let bairros = db::query!(tx, "SELECT bairro FROM taxas_por_bairro ORDER BY lower(bairro)")
            .select_as::<(String,)>()
            .await?
            .into_iter()
            .map(|(bairro,)| bairro)
            .collect::<Vec<_>>();
        Ok((regra, tempo, bairros))
    })
    .await?;
    Ok(inertia::render(
        "Cardapio/Show",
        json!({
            "loja": loja.nome,
            "catalogo": catalogo,
            "entrega": { "regra": regra, "bairros": bairros, "tempo_estimado_minutos": tempo },
        }),
    ))
}

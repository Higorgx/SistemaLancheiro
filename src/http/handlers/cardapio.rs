//! Cardápio digital aberto ao cliente, sem login (H64, RF-15 CA1, CA2).

use laravel::inertia::{self, Page};
use laravel::prelude::*;
use serde_json::json;

use crate::cardapio::{catalogo_publico, loja_publicada};

pub async fn show(Params(loja): Params<String>) -> laravel::Result<Page> {
    let loja = loja_publicada(&loja).await?.ok_or_else(|| laravel::abort(404))?;
    let catalogo = catalogo_publico(loja.id).await?;
    Ok(inertia::render(
        "Cardapio/Show",
        json!({ "loja": loja.nome, "catalogo": catalogo }),
    ))
}

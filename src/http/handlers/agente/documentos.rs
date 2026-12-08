use laravel::prelude::*;

use crate::impressao::{self, DocumentoParaImprimir};

pub async fn index(request: Request) -> laravel::Result<Json<Vec<DocumentoParaImprimir>>> {
    let loja = impressao::loja_do_agente(request.bearer_token()).await?;

    Ok(Json(impressao::fila_da_loja(loja).await?))
}

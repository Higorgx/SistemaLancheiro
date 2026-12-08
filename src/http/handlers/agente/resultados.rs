use laravel::prelude::*;
use laravel::str::Uuid;

use crate::impressao::{self, ResultadoImpressao};

// O token é conferido antes de validar o corpo: sem token a resposta é 401, sem revelar os campos.
pub async fn store(Params(documento): Params<Uuid>, request: Request) -> laravel::Result<StatusCode> {
    let loja = impressao::loja_do_agente(request.bearer_token()).await?;
    let resultado: ResultadoImpressao = request.validate().await?;

    impressao::registrar_resultado(loja, documento, resultado).await?;

    Ok(StatusCode::NO_CONTENT)
}

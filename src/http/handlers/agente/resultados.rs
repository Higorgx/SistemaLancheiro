use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::ValidRequest;

use crate::impressao::{self, ResultadoImpressao};

pub async fn store(
    Params(documento): Params<Uuid>,
    input: ValidRequest<ResultadoImpressao>,
) -> laravel::Result<StatusCode> {
    let (resultado, request) = input.into_parts();
    let loja = impressao::loja_do_agente(request.bearer_token()).await?;

    impressao::registrar_resultado(loja, documento, resultado).await?;

    Ok(StatusCode::NO_CONTENT)
}

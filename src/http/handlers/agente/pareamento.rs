//! O agente troca o código de pareamento pelo token (H44 CA1). Sem sessão: quem prova é o código.

use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::invalid;
use serde_json::json;

use crate::impressao;

#[laravel::input]
#[validate(anyone)]
pub struct Pareamento {
    #[validate(required.message("Informe o código de pareamento."), max_length(80))]
    codigo: String,
}

pub async fn store(Valid(dados): Valid<Pareamento>) -> laravel::Result<Response> {
    // Até 10 tentativas por minuto para a mesma loja: o código é curto e vale 15 minutos.
    let limite = Limit::per_minute(10);
    let loja = dados.codigo.trim().split('-').next().unwrap_or_default().to_string();
    let chave = format!("pareamento:{loja}");
    if rate_limit::check(&chave, limite).await?.is_err() {
        invalid!(codigo => "Muitas tentativas. Espere um minuto e tente de novo.");
    }
    let Some(token) = impressao::trocar_codigo_por_token(&dados.codigo).await? else {
        rate_limit::hit(&chave, limite).await?;
        invalid!(codigo => "Código de pareamento inválido, já usado ou vencido. Gere outro na tela Impressoras.");
    };
    Ok((StatusCode::CREATED, Json(json!({ "token": token }))).into_response())
}

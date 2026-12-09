//! Resposta automática com o link do cardápio para quem escreve (H98, RF-17 CA8): o Proprietário
//! liga, desliga e escolhe o texto; o link vai no fim.

use laravel::db;
use laravel::http::Request;
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;

use crate::acesso::{autorizar, loja_ativa};
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[laravel::input]
pub struct Resposta {
    #[serde(default)]
    ligada: bool,
    #[validate(max_length(300).message("Use no máximo 300 letras."))]
    texto: Option<String>,
}

impl ValidatesRequest for Resposta {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::Configuracao).await
    }
}

pub async fn update(Valid(dados): Valid<Resposta>) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    let (ligada, texto) = (dados.ligada, dados.texto.map(|texto| texto.trim().to_string()));
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE configuracoes_loja SET whatsapp_resposta_automatica = {ligada},
                    whatsapp_resposta_texto = {texto}, updated_at = now()"
        )
        .update()
        .await
    })
    .await?;
    Ok(redirect!(crate::http::handlers::configuracao_do_whatsapp::edit))
}

//! Pix na comanda ou no comprovante pela fila de impressão (H101 CA4, RF-10 CA7). O servidor monta o
//! mesmo BR Code do aparelho, com a chave cadastrada, e a impressora desenha o QR Code.

use laravel::auth::Authenticated;
use laravel::http::Request;
use laravel::http::StatusCode;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::{ValidatesRequest, invalid};
use serde_json::json;

use crate::acesso::{autorizar, loja_ativa};
use crate::http::handlers::chave_pix::pix_da_loja;
use crate::impressao::{self, escpos::QR};
use crate::models::User;
use crate::permissoes::Permissao;
use crate::pix::{Cobranca, br_code};
use crate::vendas::reais;

#[laravel::input]
pub struct PixParaImprimir {
    #[validate(required)]
    venda: Uuid,
    #[validate(required, min_value(1).message("O valor do Pix precisa ser maior que zero."))]
    valor_centavos: i64,
}

impl ValidatesRequest for PixParaImprimir {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::VendasCriar).await
    }
}

pub async fn store(usuario: Authenticated<User>, Valid(dados): Valid<PixParaImprimir>) -> laravel::Result<Response> {
    let loja = loja_ativa()?;
    let Some(pix) = pix_da_loja(loja).await?.filter(|pix| pix.modo == "chave") else {
        invalid!(venda => "A loja não tem chave Pix cadastrada.");
    };
    let (Some(chave), Some(recebedor), Some(cidade)) = (pix.chave, pix.recebedor, pix.cidade) else {
        invalid!(venda => "A loja não tem chave Pix cadastrada.");
    };
    let codigo = br_code(&Cobranca {
        chave,
        recebedor: recebedor.clone(),
        cidade,
        valor_centavos: dados.valor_centavos,
        venda: dados.venda,
    });
    let conteudo = format!(
        "Pix\nValor: {}\nRecebedor: {recebedor}\n{QR}{codigo}\nCopia e cola:\n{codigo}",
        reais(dados.valor_centavos)
    );
    let documento = impressao::enfileirar(loja, "pix", &conteudo, Some(usuario.id as i64)).await?;
    Ok((StatusCode::CREATED, Json(json!({ "documento": documento.id }))).into_response())
}

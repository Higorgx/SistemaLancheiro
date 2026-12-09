//! Pedido feito pelo cliente no cardápio digital (H65, H66, RF-15 CA2 a CA4). O servidor confere
//! como a venda do PDV: produto disponível, opções obrigatórias completas e preço.

use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidatesRequest, invalid};
use serde_json::json;

use crate::cardapio::{PedidoDoCliente, confirmar, loja_publicada};
use crate::tenant::em_loja;

/// Pedidos por loja a cada minuto, somando todos os clientes (o limite por IP fica na rota).
pub const PEDIDOS_POR_LOJA_POR_MINUTO: u32 = 30;

#[laravel::input]
pub struct Pedido {
    catalogo_versao: i64,
    total_centavos: i64,
    #[validate(min_items(1).message("O pedido está vazio."), max_items(100).message("Use no máximo 100 itens."))]
    itens: Vec<ItemDoPedido>,
}

// Cliente sem login: qualquer um pede; o limite de pedidos segura o abuso (H66 CA3).
impl ValidatesRequest for Pedido {
    async fn authorize(_: &laravel::http::Request) -> laravel::Result<bool> {
        Ok(true)
    }
}

#[laravel::input]
pub struct ItemDoPedido {
    produto_id: i64,
    quantidade: i32,
    preco_centavos: i64,
    observacao: Option<String>,
    #[serde(default)]
    opcoes: Vec<i64>,
}

pub async fn store(Params(loja): Params<String>, Valid(pedido): Valid<Pedido>) -> laravel::Result<Redirect> {
    let public_id = loja;
    let loja = loja_publicada(&public_id).await?.ok_or_else(|| laravel::abort(404))?;
    let chave = format!("cardapio:{}", loja.id);
    let limite = Limit::per_minute(PEDIDOS_POR_LOJA_POR_MINUTO);
    if rate_limit::check(&chave, limite).await?.is_err() {
        invalid!(itens => "Muitos pedidos agora. Espere um minuto e tente de novo.");
    }
    rate_limit::hit(&chave, limite).await?;

    let itens = pedido
        .itens
        .iter()
        .map(|item| {
            json!({
                "produto_id": item.produto_id,
                "quantidade": item.quantidade,
                "preco_centavos": item.preco_centavos,
                "observacao": item.observacao,
                "opcoes": item.opcoes,
            })
        })
        .collect();
    let pedido = PedidoDoCliente {
        catalogo_versao: pedido.catalogo_versao,
        total_centavos: pedido.total_centavos,
        itens,
    };
    match confirmar(loja.id, pedido).await? {
        Ok((id, _)) => Ok(redirect!(show, (public_id, id.to_string()))),
        Err(motivo) => invalid!(itens => motivo),
    }
}

/// Acompanhamento do pedido pelo link (o status entra na H68).
pub async fn show(Params((loja, pedido)): Params<(String, String)>) -> laravel::Result<Page> {
    let public_id = loja;
    let loja = loja_publicada(&public_id).await?.ok_or_else(|| laravel::abort(404))?;
    let numero = em_loja(loja.id, async |tx| {
        laravel::db::query!(
            tx,
            "SELECT numero FROM vendas WHERE uuid::text = {pedido} AND canal = 'cardapio'"
        )
        .scalar::<String>()
        .await
    })
    .await?
    .ok_or_else(|| laravel::abort(404))?;
    Ok(inertia::render(
        "Cardapio/Pedido",
        json!({ "loja": loja.nome, "link": format!("/cardapio/{public_id}"), "numero": numero }),
    ))
}

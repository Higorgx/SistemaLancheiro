//! Pedido feito pelo cliente no cardápio digital (H65, H66, RF-15 CA2 a CA4). O servidor confere
//! como a venda do PDV: produto disponível, opções obrigatórias completas e preço.

use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidatesRequest, invalid};
use serde_json::json;

use crate::cardapio::{PedidoDoCliente, confirmar, loja_publicada};
use crate::entrega::{Destino, Endereco};
use crate::tenant::em_loja;

/// Pedidos por loja a cada minuto, somando todos os clientes (o limite por IP fica na rota).
pub const PEDIDOS_POR_LOJA_POR_MINUTO: u32 = 30;

#[laravel::input]
pub struct Pedido {
    catalogo_versao: i64,
    total_centavos: i64,
    #[validate(min_items(1).message("O pedido está vazio."), max_items(100).message("Use no máximo 100 itens."))]
    itens: Vec<ItemDoPedido>,
    #[validate(required.message("Escolha entrega ou retirada."))]
    tipo_de_entrega: String,
    endereco: Option<EnderecoDoPedido>,
    latitude: Option<f64>,
    longitude: Option<f64>,
    #[serde(default)]
    taxa_centavos: i64,
    /// "whatsapp" quando o cliente veio pelo link mandado na conversa (H74 CA3).
    origem: Option<String>,
}

// Cliente sem login: qualquer um pede; o limite de pedidos segura o abuso (H66 CA3).
impl ValidatesRequest for Pedido {
    async fn authorize(_: &laravel::http::Request) -> laravel::Result<bool> {
        Ok(true)
    }
}

#[laravel::input]
pub struct EnderecoDoPedido {
    #[validate(max_length(80))]
    nome: Option<String>,
    #[validate(max_length(20))]
    telefone: Option<String>,
    #[validate(max_length(160))]
    logradouro: Option<String>,
    #[validate(max_length(20))]
    numero: Option<String>,
    #[validate(max_length(80))]
    bairro: Option<String>,
    #[validate(max_length(80))]
    cidade: Option<String>,
    #[validate(max_length(160))]
    referencia: Option<String>,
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
        tipo_de_entrega: pedido.tipo_de_entrega,
        endereco: pedido.endereco.map(|endereco| Endereco {
            nome: endereco.nome.unwrap_or_default().trim().to_string(),
            telefone: endereco.telefone.unwrap_or_default().trim().to_string(),
            logradouro: endereco.logradouro.unwrap_or_default().trim().to_string(),
            numero: endereco.numero.unwrap_or_default().trim().to_string(),
            bairro: endereco.bairro.unwrap_or_default().trim().to_string(),
            cidade: endereco.cidade.unwrap_or_default().trim().to_string(),
            referencia: endereco.referencia,
        }),
        destino: Destino {
            bairro: None,
            latitude: pedido.latitude,
            longitude: pedido.longitude,
        },
        taxa_centavos: pedido.taxa_centavos,
        pelo_whatsapp: pedido.origem.as_deref() == Some("whatsapp"),
    };
    match confirmar(loja.id, pedido).await? {
        Ok((id, _)) => Ok(redirect!(show, (public_id, id.to_string()))),
        Err(motivo) => invalid!(itens => motivo),
    }
}

/// Acompanhamento do pedido pelo link: status e estimativa (H68 CA2, CA4).
pub async fn show(Params((loja, pedido)): Params<(String, String)>) -> laravel::Result<Page> {
    let public_id = loja;
    let loja = loja_publicada(&public_id).await?.ok_or_else(|| laravel::abort(404))?;
    let venda = em_loja(loja.id, async |tx| {
        laravel::db::query!(
            tx,
            "SELECT numero, tipo_de_entrega, status_entrega, estimativa_minutos,
                    (total_centavos + taxa_entrega_centavos)::int8, created_at
             FROM vendas WHERE uuid::text = {pedido} AND canal IN ('cardapio', 'whatsapp')"
        )
        .select_as::<(
            String,
            Option<String>,
            Option<String>,
            Option<i32>,
            i64,
            laravel::time::Timestamp,
        )>()
        .await
        .map(|linhas| linhas.into_iter().next())
    })
    .await?
    .ok_or_else(|| laravel::abort(404))?;
    let (numero, tipo, status, estimativa, total, criado_em) = venda;
    Ok(inertia::render(
        "Cardapio/Pedido",
        json!({
            "loja": loja.nome,
            "link": format!("/cardapio/{public_id}"),
            "numero": numero,
            "tipo_de_entrega": tipo,
            "status": status,
            "estimativa_minutos": estimativa,
            "total_centavos": total,
            "criado_em": criado_em,
        }),
    ))
}

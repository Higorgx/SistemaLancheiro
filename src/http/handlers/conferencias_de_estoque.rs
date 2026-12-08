//! Conferência de estoque do PDV antes de receber (H58, RF-13 erro): o que falta para o pedido e a
//! regra da loja (avisar ou bloquear). Só vale com internet; sem conexão o PDV segue (D-52).

use laravel::db;
use laravel::http::Request;
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;
use serde::Serialize;

use crate::acesso::{autorizar, loja_ativa};
use crate::estoque::{Falta, faltas};
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[laravel::input]
pub struct Pedido {
    #[validate(max_items(200).message("Use no máximo 200 itens."))]
    itens: Vec<ItemDoPedido>,
}

#[laravel::input]
pub struct ItemDoPedido {
    produto_id: i64,
    #[validate(min_value(1).message("Quantidade inválida."))]
    quantidade: i32,
    #[serde(default)]
    opcoes: Vec<i64>,
}

impl ValidatesRequest for Pedido {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::VendasCriar).await
    }
}

#[derive(Debug, Serialize)]
pub struct Conferencia {
    /// `avisar` ou `bloquear`, da configuração da loja.
    regra: String,
    faltas: Vec<Falta>,
}

pub async fn store(Valid(dados): Valid<Pedido>) -> laravel::Result<Json<Conferencia>> {
    let pedido = serde_json::to_string(
        &dados
            .itens
            .iter()
            .map(|item| serde_json::json!({ "produto_id": item.produto_id, "quantidade": item.quantidade, "opcoes": item.opcoes }))
            .collect::<Vec<_>>(),
    )?;
    let loja = loja_ativa()?;
    let conferencia = em_loja(loja, async |tx| {
        let regra = db::query!(tx, "SELECT estoque_insuficiente FROM configuracoes_loja")
            .scalar::<String>()
            .await?
            .unwrap_or_else(|| "avisar".to_string());
        Ok(Conferencia {
            regra,
            faltas: faltas(tx, &pedido).await?,
        })
    })
    .await?;
    Ok(Json(conferencia))
}

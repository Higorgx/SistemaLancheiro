//! Garçom lança itens na comanda da mesa pelo celular, com conexão (H71, RF-16 CA2, D-07).

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};
use serde_json::json;

use crate::acesso::{autorizar, loja_ativa};
use crate::http::handlers::mesas;
use crate::mesas::{exigir_modulo, lancar};
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[laravel::input]
pub struct Lancamento {
    catalogo_versao: i64,
    total_centavos: i64,
    #[validate(min_items(1).message("Escolha ao menos um item."), max_items(100).message("Use no máximo 100 itens."))]
    itens: Vec<ItemLancado>,
}

#[laravel::input]
pub struct ItemLancado {
    produto_id: i64,
    quantidade: i32,
    preco_centavos: i64,
    observacao: Option<String>,
    #[serde(default)]
    opcoes: Vec<i64>,
}

impl ValidatesRequest for Lancamento {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::VendasCriar).await
    }
}

pub async fn store(
    usuario: Authenticated<User>,
    Params(comanda): Params<i64>,
    Valid(lancamento): Valid<Lancamento>,
) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    exigir_modulo(loja).await?;
    let mesa = em_loja(loja, async |tx| {
        db::query!(tx, "SELECT mesa_id FROM comandas WHERE id = {comanda}")
            .scalar::<i64>()
            .await
    })
    .await?
    .ok_or_else(|| laravel::abort(404))?;
    let itens: Vec<_> = lancamento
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
    let pedido = json!({
        "catalogo_versao": lancamento.catalogo_versao,
        "total_centavos": lancamento.total_centavos,
        "itens": itens,
    });
    match lancar(loja, comanda, usuario.id as i64, pedido).await? {
        Ok(numero) => inertia::flash("aviso", format!("Pedido {numero} enviado à cozinha."))?,
        Err(motivo) => invalid!(itens => motivo),
    }
    Ok(redirect!(mesas::show, mesa))
}

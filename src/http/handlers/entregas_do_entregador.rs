//! Link do entregador (H142): sem login, o entregador vê o pedido que leva e marca "Saí" e
//! "Entreguei". O link vale para uma entrega só; depois de entregue, não mostra mais nada.

use laravel::db;
use laravel::http::Request;
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;
use serde::Serialize;
use serde_json::json;

use crate::tenant::{em_loja, na_plataforma};

#[derive(Debug, Serialize, db::FromRow)]
struct EntregaNaRua {
    numero: String,
    status_entrega: String,
    situacao: String,
    #[db(json)]
    entrega: Option<serde_json::Value>,
    total_centavos: i64,
    taxa_entrega_centavos: i32,
    pagamento_previsto: Option<String>,
    troco_para_centavos: Option<i64>,
}

async fn loja(public_id: String) -> laravel::Result<i64> {
    na_plataforma(async move |tx| {
        db::query!(tx, "SELECT id FROM lojas WHERE public_id::text = {public_id}")
            .scalar::<i64>()
            .await
    })
    .await?
    .ok_or_else(|| laravel::abort(404))
}

async fn entrega(loja: i64, segredo: String) -> laravel::Result<EntregaNaRua> {
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT numero, status_entrega, situacao, entrega,
                    total_centavos::int8 AS total_centavos, taxa_entrega_centavos,
                    pagamento_previsto, troco_para_centavos
             FROM vendas
             WHERE link_do_entregador::text = {segredo} AND tipo_de_entrega = 'entrega'"
        )
        .select_as::<EntregaNaRua>()
        .await
        .map(|linhas| linhas.into_iter().next())
    })
    .await?
    .ok_or_else(|| laravel::abort(404))
}

fn terminou(entrega: &EntregaNaRua) -> bool {
    entrega.status_entrega == "entregue" || matches!(entrega.situacao.as_str(), "cancelada" | "estornada")
}

pub async fn show(Params((public_id, segredo)): Params<(String, String)>) -> laravel::Result<Page> {
    let entrega = entrega(loja(public_id).await?, segredo).await?;
    // Terminada: endereço e telefone do cliente não ficam mais à mostra.
    let props = if terminou(&entrega) {
        json!({ "numero": entrega.numero, "terminou": true })
    } else {
        json!({ "terminou": false, "entrega": entrega })
    };
    Ok(inertia::render("Entregador/Show", props))
}

#[laravel::input]
pub struct Passo {
    #[validate(required, one_of("saiu", "entregue").message("Escolha Saí ou Entreguei."))]
    acao: String,
}

// Sem login: quem tem o link é o entregador daquela entrega.
impl ValidatesRequest for Passo {
    async fn authorize(_: &Request) -> laravel::Result<bool> {
        Ok(true)
    }
}

/// "Saí" vale antes da saída; "Entreguei", só depois dela. Toque repetido não pula etapa.
pub async fn update(
    Params((public_id, segredo)): Params<(String, String)>,
    Valid(passo): Valid<Passo>,
) -> laravel::Result<Redirect> {
    let loja = loja(public_id.clone()).await?;
    // Link trocado ou inventado: 404, como na leitura.
    entrega(loja, segredo.clone()).await?;
    let acao = passo.acao;
    let link = segredo.clone();
    em_loja(loja, async |tx| {
        let venda = db::query!(
            tx,
            "UPDATE vendas
             SET status_entrega = CASE {acao} WHEN 'saiu' THEN 'saiu_para_entrega' ELSE 'entregue' END,
                 entregue_em = CASE {acao} WHEN 'saiu' THEN NULL ELSE now() END,
                 updated_at = now()
             WHERE link_do_entregador::text = {link} AND tipo_de_entrega = 'entrega'
               AND situacao NOT IN ('cancelada', 'estornada')
               AND CASE {acao} WHEN 'saiu' THEN status_entrega IN ('recebido', 'em_preparo')
                               ELSE status_entrega = 'saiu_para_entrega' END
             RETURNING id"
        )
        .scalar::<i64>()
        .await?;
        if let Some(venda) = venda
            && acao == "saiu"
        {
            crate::whatsapp::avisar_status(tx, venda, "saiu").await?;
        }
        Ok(())
    })
    .await?;
    Ok(redirect!(show, (public_id, segredo)))
}

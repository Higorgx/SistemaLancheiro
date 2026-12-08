use laravel::db;
use laravel::inertia::{self, Page, props};
use serde::Serialize;
use serde_json::json;

use crate::acesso::loja_ativa;
use crate::tenant::em_loja;

/// O que a loja já fez dos primeiros passos e o que pede atenção agora.
#[derive(Debug, Serialize)]
struct Situacao {
    produtos: i64,
    impressora_configurada: bool,
    falhas_de_impressao: i64,
}

async fn situacao(loja: i64) -> laravel::Result<Situacao> {
    em_loja(loja, async |tx| {
        let agentes = db::query!(tx, "SELECT count(*) FROM agentes_impressao WHERE revogado_em IS NULL")
            .scalar::<i64>()
            .await?;
        let produtos = db::query!(tx, "SELECT count(*) FROM produtos").scalar::<i64>().await?;
        let falhas = db::query!(tx, "SELECT count(*) FROM documentos_impressao WHERE estado = 'falha'")
            .scalar::<i64>()
            .await?;
        Ok(Situacao {
            produtos: produtos.unwrap_or(0),
            impressora_configurada: agentes.unwrap_or(0) > 0,
            falhas_de_impressao: falhas.unwrap_or(0),
        })
    })
    .await
}

#[laravel::auth::page(home)]
pub async fn index() -> laravel::Result<Page> {
    let loja = loja_ativa()?;

    // ponytail: vendas, pedidos e caixa ficam zerados até existirem as tabelas de venda (F4) e caixa (F5).
    let hoje = json!({ "vendas": 0, "pedidos": 0, "caixa_aberto": false });

    Ok(inertia::render(
        "Painel/Index",
        props! {
            hoje,
            situacao => inertia::defer(async move || situacao(loja).await),
        },
    ))
}

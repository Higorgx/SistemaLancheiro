use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use serde::Serialize;

use crate::acesso::{loja_ativa, perfil_na_loja};
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

/// O que a loja já fez dos primeiros passos e o que pede atenção agora.
#[derive(Debug, Serialize)]
struct Situacao {
    produtos: i64,
    impressora_configurada: bool,
    falhas_de_impressao: i64,
    /// Insumos abaixo do mínimo ou em falta (H58 CA1); nulo para quem não vê o estoque.
    estoque_baixo: Option<i64>,
}

/// Resumo do dia na hora de Brasília: vendas válidas, quantos pedidos e se há caixa aberto em algum aparelho.
#[derive(Debug, Serialize, db::FromRow)]
struct Hoje {
    vendas: i64,
    pedidos: i64,
    caixa_aberto: bool,
}

async fn hoje(loja: i64) -> laravel::Result<Hoje> {
    em_loja(loja, async |tx| {
        let linhas = db::query!(
            tx,
            "SELECT coalesce(sum(total_centavos), 0)::int8 AS vendas, count(*) AS pedidos,
                    EXISTS (SELECT 1 FROM caixas WHERE fechado_em IS NULL) AS caixa_aberto
             FROM vendas
             WHERE situacao NOT IN ('cancelada', 'estornada')
               AND (criada_no_aparelho_em AT TIME ZONE 'America/Sao_Paulo')::date
                   = (now() AT TIME ZONE 'America/Sao_Paulo')::date"
        )
        .select_as::<Hoje>()
        .await?;
        Ok(linhas.into_iter().next().expect("agregado sempre devolve uma linha"))
    })
    .await
}

async fn situacao(loja: i64, ve_estoque: bool) -> laravel::Result<Situacao> {
    em_loja(loja, async |tx| {
        let agentes = db::query!(tx, "SELECT count(*) FROM agentes_impressao WHERE revogado_em IS NULL")
            .scalar::<i64>()
            .await?;
        let produtos = db::query!(tx, "SELECT count(*) FROM produtos").scalar::<i64>().await?;
        let falhas = db::query!(tx, "SELECT count(*) FROM documentos_impressao WHERE estado = 'falha'")
            .scalar::<i64>()
            .await?;
        let estoque_baixo = if ve_estoque {
            db::query!(tx, "SELECT count(*) FROM insumos WHERE saldo < minimo")
                .scalar::<i64>()
                .await?
        } else {
            None
        };
        Ok(Situacao {
            produtos: produtos.unwrap_or(0),
            impressora_configurada: agentes.unwrap_or(0) > 0,
            falhas_de_impressao: falhas.unwrap_or(0),
            estoque_baixo,
        })
    })
    .await
}

#[laravel::auth::page(home)]
pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    let loja = loja_ativa()?;
    let ve_estoque = perfil_na_loja(loja, usuario.id as i64)
        .await?
        .is_some_and(|perfil| perfil.permissoes().contains(&Permissao::EstoqueVer));

    let hoje = hoje(loja).await?;

    Ok(inertia::render(
        "Painel/Index",
        props! {
            hoje,
            situacao => inertia::defer(async move || situacao(loja, ve_estoque).await),
        },
    ))
}

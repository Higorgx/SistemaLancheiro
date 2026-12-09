//! Fluxo de caixa por período (H86, RF-20 CA4): por dia, o que entrou das vendas e das contas a
//! receber e o que saiu nas contas a pagar e nas despesas. Sem período, o mês corrente.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use serde::Serialize;
use serde_json::json;

use crate::acesso::{exigir, loja_ativa, perfil_na_loja};
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

/// Período mais longo de uma consulta, para a tela não crescer sem fim.
pub const DIAS_NO_PERIODO: i32 = 366;

#[laravel::query]
pub struct Periodo {
    de: Option<String>,
    ate: Option<String>,
}

#[derive(Debug, Serialize, db::FromRow)]
pub struct Dia {
    pub dia: String,
    pub vendas_centavos: i64,
    pub recebimentos_centavos: i64,
    pub pagamentos_centavos: i64,
    pub despesas_centavos: i64,
}

#[derive(Debug, Serialize, db::FromRow)]
pub struct Despesa {
    pub id: i64,
    pub categoria: String,
    pub descricao: Option<String>,
    pub valor_centavos: i64,
    pub data: String,
}

pub async fn index(usuario: Authenticated<User>, Query(periodo): Query<Periodo>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::FinanceiroVer).await?;
    let loja = loja_ativa()?;
    let pode_lancar = perfil_na_loja(loja, usuario.id as i64)
        .await?
        .is_some_and(|perfil| perfil.permissoes().contains(&Permissao::FinanceiroLancar));
    let data =
        |texto: Option<String>| texto.filter(|texto| laravel::time::civil::Date::strptime("%Y-%m-%d", texto).is_ok());
    let (de, ate) = (data(periodo.de), data(periodo.ate));
    let (de, ate, dias, despesas, categorias) = em_loja(loja, async |tx| {
        let (de, ate) = db::query!(
            tx,
            "WITH hoje AS (SELECT (now() AT TIME ZONE 'America/Sao_Paulo')::date AS dia),
                  inicio AS (SELECT coalesce({de}::date, date_trunc('month', hoje.dia)::date) AS dia FROM hoje)
             SELECT inicio.dia::text,
                    least(greatest(coalesce({ate}::date, hoje.dia), inicio.dia), inicio.dia + {DIAS_NO_PERIODO})::text
             FROM hoje, inicio"
        )
        .select_as::<(String, String)>()
        .await?
        .remove(0);
        let dias = db::query!(
            tx,
            "WITH vendas AS (
                 SELECT (feito_no_aparelho_em AT TIME ZONE 'America/Sao_Paulo')::date AS dia, sum(valor_centavos) AS valor
                 FROM pagamentos WHERE revertido_em IS NULL GROUP BY 1),
             baixas AS (
                 SELECT b.pago_em AS dia,
                        sum(b.valor_centavos) FILTER (WHERE c.tipo = 'receber') AS recebido,
                        sum(b.valor_centavos) FILTER (WHERE c.tipo = 'pagar') AS pago
                 FROM baixas_de_conta b JOIN contas c ON c.id = b.conta_id GROUP BY 1),
             gastos AS (SELECT data AS dia, sum(valor_centavos) AS valor FROM despesas GROUP BY 1)
             SELECT d.dia::text AS dia,
                    coalesce(vendas.valor, 0)::int8 AS vendas_centavos,
                    coalesce(baixas.recebido, 0)::int8 AS recebimentos_centavos,
                    coalesce(baixas.pago, 0)::int8 AS pagamentos_centavos,
                    coalesce(gastos.valor, 0)::int8 AS despesas_centavos
             FROM generate_series({de}::date, {ate}::date, interval '1 day') AS g (dia)
             CROSS JOIN LATERAL (SELECT g.dia::date AS dia) d
             LEFT JOIN vendas ON vendas.dia = d.dia
             LEFT JOIN baixas ON baixas.dia = d.dia
             LEFT JOIN gastos ON gastos.dia = d.dia
             WHERE vendas.dia IS NOT NULL OR baixas.dia IS NOT NULL OR gastos.dia IS NOT NULL
             ORDER BY d.dia"
        )
        .select_as::<Dia>()
        .await?;
        let despesas = db::query!(
            tx,
            "SELECT id, categoria, descricao, valor_centavos, data::text AS data FROM despesas
             WHERE data BETWEEN {de}::date AND {ate}::date ORDER BY data DESC, id DESC"
        )
        .select_as::<Despesa>()
        .await?;
        let categorias = db::query!(tx, "SELECT DISTINCT categoria FROM despesas ORDER BY categoria")
            .select_as::<(String,)>()
            .await?
            .into_iter()
            .map(|(categoria,)| categoria)
            .collect::<Vec<_>>();
        Ok((de, ate, dias, despesas, categorias))
    })
    .await?;
    let entradas: i64 = dias
        .iter()
        .map(|dia| dia.vendas_centavos + dia.recebimentos_centavos)
        .sum();
    let saidas: i64 = dias
        .iter()
        .map(|dia| dia.pagamentos_centavos + dia.despesas_centavos)
        .sum();
    Ok(inertia::render(
        "FluxoDeCaixa/Index",
        json!({
            "periodo": { "de": de, "ate": ate },
            "dias": dias,
            "totais": { "entradas_centavos": entradas, "saidas_centavos": saidas, "saldo_centavos": entradas - saidas },
            "despesas": despesas,
            "categorias": categorias,
            "pode_lancar": pode_lancar,
        }),
    ))
}

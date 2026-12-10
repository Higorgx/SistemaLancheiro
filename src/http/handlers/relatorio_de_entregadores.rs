//! Entregas por entregador no período (D-126): quantas cada um fez, as taxas e o valor dos pedidos,
//! com a lista dos pedidos para conferir o acerto. O dia vira às 5 h, como no acerto (H113).

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::acesso::{exigir, loja_ativa};
use crate::models::User;
use crate::permissoes::Permissao;
use crate::relatorios::{Periodo, resolver};
use crate::tenant::em_loja;

#[derive(Debug, Serialize, db::FromRow)]
pub struct DoEntregador {
    pub entregador: String,
    pub entregas: i64,
    pub taxas_centavos: i64,
    pub pedidos_centavos: i64,
    pub a_receber_centavos: i64,
    #[db(json)]
    pub pedidos: Vec<PedidoEntregue>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PedidoEntregue {
    pub numero: String,
    pub entregue_em: String,
    pub total_centavos: i64,
    pub pago: bool,
}

pub async fn index(usuario: Authenticated<User>, Query(periodo): Query<Periodo>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::RelatoriosVer).await?;
    let loja = loja_ativa()?;
    let (de, ate, entregadores) = em_loja(loja, async |tx| {
        let (de, ate) = resolver(tx, &periodo).await?;
        let entregadores = db::query!(
            tx,
            "WITH feitas AS (
                 SELECT v.entregador_id, v.numero, v.entregue_em, v.situacao,
                        (v.total_centavos + v.taxa_entrega_centavos)::int8 AS total, v.taxa_entrega_centavos::int8 AS taxa
                 FROM vendas v
                 WHERE v.tipo_de_entrega = 'entrega' AND v.status_entrega = 'entregue'
                   AND v.situacao NOT IN ('cancelada', 'estornada')
                   AND (v.entregue_em AT TIME ZONE 'America/Sao_Paulo' - interval '5 hours')::date
                       BETWEEN {de}::date AND {ate}::date)
             SELECT coalesce(e.nome, 'Sem entregador') AS entregador, count(*) AS entregas,
                    sum(f.taxa)::int8 AS taxas_centavos, sum(f.total)::int8 AS pedidos_centavos,
                    coalesce(sum(f.total) FILTER (WHERE f.situacao = 'pendente'), 0)::int8 AS a_receber_centavos,
                    json_agg(json_build_object(
                        'numero', f.numero,
                        'entregue_em', to_char(f.entregue_em AT TIME ZONE 'America/Sao_Paulo', 'DD/MM HH24:MI'),
                        'total_centavos', f.total, 'pago', f.situacao = 'paga') ORDER BY f.entregue_em) AS pedidos
             FROM feitas f LEFT JOIN entregadores e ON e.id = f.entregador_id
             GROUP BY e.id, e.nome
             ORDER BY count(*) DESC, lower(coalesce(e.nome, ''))"
        )
        .select_as::<DoEntregador>()
        .await?;
        Ok((de, ate, entregadores))
    })
    .await?;
    Ok(inertia::render(
        "Relatorios/Entregadores",
        json!({ "periodo": { "de": de, "ate": ate }, "entregadores": entregadores }),
    ))
}

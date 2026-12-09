//! Relatório de vendas do período (H87, RF-21 CA1, RNF-09): por canal, com canceladas, estornadas
//! e devoluções de cada um, e por forma de pagamento. Quem não vê todas as vendas (Vendedor) vê só
//! as próprias.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use serde::Serialize;
use serde_json::json;

use crate::acesso::{exigir, loja_ativa, perfil_na_loja};
use crate::models::User;
use crate::permissoes::Permissao;
use crate::relatorios::{Periodo, resolver};
use crate::tenant::em_loja;

#[derive(Debug, Serialize, db::FromRow)]
pub struct PorCanal {
    pub canal: String,
    pub vendas: i64,
    pub total_centavos: i64,
    pub canceladas: i64,
    pub canceladas_centavos: i64,
    pub estornadas: i64,
    pub estornadas_centavos: i64,
    pub devolvido_centavos: i64,
}

#[derive(Debug, Serialize, db::FromRow)]
pub struct PorForma {
    pub forma: String,
    pub pagamentos: i64,
    pub total_centavos: i64,
}

pub async fn index(usuario: Authenticated<User>, Query(periodo): Query<Periodo>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::RelatoriosVer).await?;
    let loja = loja_ativa()?;
    let usuario_id = usuario.id as i64;
    let todas = perfil_na_loja(loja, usuario_id)
        .await?
        .is_some_and(|perfil| perfil.permissoes().contains(&Permissao::VendasVerTodas));
    // Sem "ver todas", o filtro prende no próprio usuário; com, fica nulo e não filtra.
    let so_de = (!todas).then_some(usuario_id);
    let (de, ate, canais, formas) = em_loja(loja, async |tx| {
        let (de, ate) = resolver(tx, &periodo).await?;
        let canais = db::query!(
            tx,
            "WITH do_periodo AS (
                 SELECT * FROM vendas
                 WHERE (criada_no_aparelho_em AT TIME ZONE 'America/Sao_Paulo')::date BETWEEN {de}::date AND {ate}::date
                   AND ({so_de}::bigint IS NULL OR usuario_id = {so_de}))
             SELECT v.canal,
                    count(*) FILTER (WHERE v.situacao NOT IN ('cancelada', 'estornada')) AS vendas,
                    coalesce(sum(v.total_centavos) FILTER (WHERE v.situacao NOT IN ('cancelada', 'estornada')), 0)::int8
                        AS total_centavos,
                    count(*) FILTER (WHERE v.situacao = 'cancelada') AS canceladas,
                    coalesce(sum(v.total_centavos) FILTER (WHERE v.situacao = 'cancelada'), 0)::int8 AS canceladas_centavos,
                    count(*) FILTER (WHERE v.situacao = 'estornada') AS estornadas,
                    coalesce(sum(v.total_centavos) FILTER (WHERE v.situacao = 'estornada'), 0)::int8 AS estornadas_centavos,
                    coalesce((SELECT sum(s.valor_centavos) FROM saidas_de_correcao s
                              WHERE s.acao = 'devolucao' AND s.venda_id IN (SELECT id FROM do_periodo d
                                                                             WHERE d.canal = v.canal)), 0)::int8
                        AS devolvido_centavos
             FROM do_periodo v GROUP BY v.canal ORDER BY v.canal"
        )
        .select_as::<PorCanal>()
        .await?;
        let formas = db::query!(
            tx,
            "SELECT CASE WHEN p.forma = 'cartao' THEN 'cartao_' || p.cartao_tipo ELSE p.forma END AS forma,
                    count(*) AS pagamentos, sum(p.valor_centavos)::int8 AS total_centavos
             FROM pagamentos p JOIN vendas v ON v.id = p.venda_id
             WHERE p.revertido_em IS NULL
               AND (p.feito_no_aparelho_em AT TIME ZONE 'America/Sao_Paulo')::date BETWEEN {de}::date AND {ate}::date
               AND ({so_de}::bigint IS NULL OR v.usuario_id = {so_de})
             GROUP BY 1 ORDER BY 1"
        )
        .select_as::<PorForma>()
        .await?;
        Ok((de, ate, canais, formas))
    })
    .await?;
    Ok(inertia::render(
        "Relatorios/Vendas",
        json!({
            "periodo": { "de": de, "ate": ate },
            "so_as_minhas": !todas,
            "canais": canais,
            "formas": formas,
        }),
    ))
}

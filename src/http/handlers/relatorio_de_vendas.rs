//! Relatório de vendas do período (H87, RF-21 CA1, RNF-09): por canal, com canceladas, estornadas
//! e devoluções de cada um, por modalidade (balcão, retirada, entrega, mesa) e por forma de pagamento. Quem não vê todas as vendas (Vendedor) vê só
//! as próprias. CMV e margem só para quem pode (H89, RN-13).

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use serde::Serialize;
use serde_json::json;

use crate::acesso::{exigir, loja_ativa, perfil_na_loja};
use crate::models::User;
use crate::permissoes::Permissao;
use crate::relatorios::{Periodo, resolver, ve_margem};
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

/// Como o pedido chegou ao cliente, seja qual for a origem: balcão, retirada, levar na mesa,
/// entrega ou mesa.
#[derive(Debug, Serialize, db::FromRow)]
pub struct PorModalidade {
    pub modalidade: String,
    pub vendas: i64,
    pub total_centavos: i64,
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
    let perfil = perfil_na_loja(loja, usuario_id).await?;
    let todas = perfil
        .as_ref()
        .is_some_and(|perfil| perfil.permissoes().contains(&Permissao::VendasVerTodas));
    let proprietario = perfil
        .as_ref()
        .is_some_and(|perfil| perfil.chave.as_deref() == Some("proprietario"));
    // Exportações em CSV que o usuário pode baixar (H90).
    let permissoes = perfil.as_ref().map(|perfil| perfil.permissoes()).unwrap_or_default();
    let exportar: Vec<&str> = if permissoes.contains(&Permissao::RelatoriosExportar) {
        let contas = permissoes.contains(&Permissao::FinanceiroVer);
        ["vendas", "caixa", "contas"]
            .into_iter()
            .filter(|tipo| contas || *tipo != "contas")
            .collect()
    } else {
        Vec::new()
    };
    // Sem "ver todas", o filtro prende no próprio usuário; com, fica nulo e não filtra.
    let so_de = (!todas).then_some(usuario_id);
    let (de, ate, canais, modalidades, formas, margem, liberada) = em_loja(loja, async |tx| {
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
        let modalidades = db::query!(
            tx,
            "SELECT CASE WHEN tipo_de_entrega = 'entrega' THEN 'entrega'
                         WHEN tipo_de_entrega = 'retirada' AND levar_na_mesa IS NOT NULL THEN 'levar_na_mesa'
                         WHEN tipo_de_entrega = 'retirada' THEN 'retirada'
                         WHEN comanda_id IS NOT NULL OR canal = 'mesa' THEN 'mesa'
                         ELSE 'balcao' END AS modalidade,
                    count(*) AS vendas, sum(total_centavos)::int8 AS total_centavos
             FROM vendas
             WHERE (criada_no_aparelho_em AT TIME ZONE 'America/Sao_Paulo')::date BETWEEN {de}::date AND {ate}::date
               AND ({so_de}::bigint IS NULL OR usuario_id = {so_de})
               AND situacao NOT IN ('cancelada', 'estornada')
             GROUP BY 1 ORDER BY 1"
        )
        .select_as::<PorModalidade>()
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
        // CMV pelo custo gravado no movimento de estoque de cada venda válida (com as reversões das
        // devoluções); receita é o total das válidas menos o devolvido.
        let margem = if ve_margem(tx, perfil.as_ref()).await? {
            let (receita, cmv) = db::query!(
                tx,
                "WITH validas AS (
                     SELECT id, total_centavos FROM vendas
                     WHERE (criada_no_aparelho_em AT TIME ZONE 'America/Sao_Paulo')::date
                           BETWEEN {de}::date AND {ate}::date
                       AND situacao NOT IN ('cancelada', 'estornada'))
                 SELECT (coalesce((SELECT sum(total_centavos) FROM validas), 0)
                         - coalesce((SELECT sum(valor_centavos) FROM saidas_de_correcao
                                     WHERE acao = 'devolucao' AND venda_id IN (SELECT id FROM validas)), 0))::int8,
                        round(coalesce((SELECT -sum(quantidade * custo_unitario_centavos) FROM movimentos_de_estoque
                                        WHERE tipo IN ('venda', 'reversao_de_venda')
                                          AND venda_id IN (SELECT id FROM validas)), 0))::int8"
            )
            .select_as::<(i64, i64)>()
            .await?
            .remove(0);
            Some(json!({ "receita_centavos": receita, "cmv_centavos": cmv, "margem_centavos": receita - cmv }))
        } else {
            None
        };
        let liberada = if proprietario {
            db::query!(tx, "SELECT margem_liberada_ao_gerente FROM configuracoes_loja")
                .scalar::<bool>()
                .await?
        } else {
            None
        };
        Ok((de, ate, canais, modalidades, formas, margem, liberada))
    })
    .await?;
    let mut props = json!({
        "periodo": { "de": de, "ate": ate },
        "so_as_minhas": !todas,
        "canais": canais,
        "modalidades": modalidades,
        "formas": formas,
        "exportar": exportar,
    });
    // Sem direito, a chave nem existe nas props (H89 CA2).
    if let Some(margem) = margem {
        props["margem"] = margem;
    }
    if let Some(liberada) = liberada {
        props["margem_liberada_ao_gerente"] = json!(liberada);
    }
    Ok(inertia::render("Relatorios/Vendas", props))
}

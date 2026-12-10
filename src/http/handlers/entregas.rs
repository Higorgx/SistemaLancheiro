//! Entregas e retiradas em andamento (H68, RF-05 CA2 a CA5, UC-07): o operador vê endereço, taxa e
//! estimativa, associa o entregador e avança o status.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Request;
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::{ValidatesRequest, invalid};
use serde::Serialize;
use serde_json::json;

use crate::acesso::{autorizar, exigir, loja_ativa};
use crate::entrega::proximo_status;
use crate::http::handlers::caixas::PedidoAReceber;
use crate::models::{Loja, User};
use crate::permissoes::Permissao;
use crate::tenant::{em_loja, na_plataforma};

#[derive(Debug, Serialize, db::FromRow)]
struct Entrega {
    id: i64,
    numero: String,
    canal: String,
    tipo_de_entrega: String,
    status_entrega: String,
    #[db(json)]
    entrega: Option<serde_json::Value>,
    total_centavos: i64,
    taxa_entrega_centavos: i32,
    estimativa_minutos: Option<i32>,
    entregador_id: Option<i64>,
    criada_no_aparelho_em: Timestamp,
    situacao: String,
    pagamento_previsto: Option<String>,
    troco_para_centavos: Option<i64>,
    /// Endereço completo do link do entregador (H142), quando já tem entregador.
    link_do_entregador: Option<String>,
    /// Retirada que a loja leva até a mesa do cliente.
    levar_na_mesa: Option<String>,
}

#[derive(Debug, Serialize, db::FromRow)]
struct Entregador {
    id: i64,
    nome: String,
    telefone: Option<String>,
}

/// Acerto do fim do dia (H113): entregas feitas hoje por entregador e a soma das taxas.
#[derive(Debug, Serialize, db::FromRow)]
struct Acerto {
    entregador: String,
    entregas: i64,
    taxas_centavos: i64,
}

pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::VendasCriar).await?;
    let loja = loja_ativa()?;
    let public_id = na_plataforma(async |_| Loja::find(loja).await)
        .await?
        .ok_or_else(|| laravel::abort(404))?
        .public_id;
    let inicio_do_link = format!(
        "{}/entregador/{public_id}/",
        laravel::config().app.url.trim_end_matches('/')
    );
    let (entregas, entregadores, acerto, a_receber) = em_loja(loja, async |tx| {
        // Em andamento, da mais antiga (sai primeiro) à mais nova; depois as terminadas nas últimas
        // 12 horas, mais novas primeiro.
        let entregas = db::query!(
            tx,
            "SELECT id, numero, canal, tipo_de_entrega, status_entrega, entrega, total_centavos::int8 AS total_centavos,
                    taxa_entrega_centavos, estimativa_minutos, entregador_id, criada_no_aparelho_em,
                    situacao, pagamento_previsto, troco_para_centavos, levar_na_mesa,
                    {inicio_do_link} || link_do_entregador::text AS link_do_entregador
             FROM vendas
             WHERE tipo_de_entrega = 'entrega'
               AND (status_entrega NOT IN ('entregue', 'retirado') OR updated_at > now() - interval '12 hours')
             ORDER BY status_entrega IN ('entregue', 'retirado'),
                      CASE WHEN status_entrega IN ('entregue', 'retirado') THEN NULL ELSE criada_no_aparelho_em END,
                      criada_no_aparelho_em DESC
             LIMIT 100"
        )
        .select_as::<Entrega>()
        .await?;
        let entregadores = db::query!(
            tx,
            "SELECT id, nome, telefone FROM entregadores WHERE ativo ORDER BY lower(nome)"
        )
        .select_as::<Entregador>()
        .await?;
        // O dia do acerto vira às 5 h: a loja que fecha às 2 h acerta a noite inteira.
        let acerto = db::query!(
            tx,
            "SELECT e.nome AS entregador, count(*) AS entregas, sum(v.taxa_entrega_centavos)::int8 AS taxas_centavos
             FROM vendas v JOIN entregadores e ON e.id = v.entregador_id
             WHERE v.status_entrega = 'entregue'
               AND v.situacao NOT IN ('cancelada', 'estornada')
               AND (v.entregue_em AT TIME ZONE 'America/Sao_Paulo' - interval '5 hours')::date
                   = (now() AT TIME ZONE 'America/Sao_Paulo' - interval '5 hours')::date
             GROUP BY e.id, e.nome ORDER BY lower(e.nome)"
        )
        .select_as::<Acerto>()
        .await?;
        // Entregue e ainda não pago: o entregador presta contas e o caixa recebe (D-126).
        let a_receber = db::query!(
            tx,
            "SELECT v.id, v.numero, v.entrega ->> 'nome' AS nome, e.nome AS entregador,
                    greatest(v.total_centavos + v.taxa_entrega_centavos + v.taxa_servico_centavos
                             - coalesce((SELECT sum(p.valor_centavos) FROM pagamentos p
                                         WHERE p.venda_id = v.id AND p.revertido_em IS NULL), 0), 0)::int8
                        AS falta_centavos,
                    v.pagamento_previsto, v.troco_para_centavos, true AS pronto, NULL::text AS levar_na_mesa
             FROM vendas v LEFT JOIN entregadores e ON e.id = v.entregador_id
             WHERE v.tipo_de_entrega = 'entrega' AND v.status_entrega = 'entregue' AND v.situacao = 'pendente'
             ORDER BY lower(e.nome), v.entregue_em, v.id"
        )
        .select_as::<PedidoAReceber>()
        .await?;
        Ok((entregas, entregadores, acerto, a_receber))
    })
    .await?;
    Ok(inertia::render(
        "Entregas/Index",
        json!({ "entregas": entregas, "entregadores": entregadores, "acerto": acerto, "a_receber": a_receber }),
    ))
}

#[laravel::input]
pub struct Mudanca {
    entregador_id: Option<i64>,
    #[serde(default)]
    avancar: bool,
}

impl ValidatesRequest for Mudanca {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::VendasCriar).await
    }
}

/// Associa o entregador (só em entrega) e avança o status um passo (CA3, CA4).
pub async fn update(Params(venda): Params<i64>, Valid(dados): Valid<Mudanca>) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    let (entregador, avancar) = (dados.entregador_id, dados.avancar);
    let recusa = em_loja(loja, async |tx| {
        let Some((tipo, status)) = db::query!(
            tx,
            "SELECT tipo_de_entrega, status_entrega FROM vendas
             WHERE id = {venda} AND tipo_de_entrega IS NOT NULL FOR UPDATE"
        )
        .select_as::<(String, String)>()
        .await?
        .into_iter()
        .next() else {
            return Err(laravel::abort(404));
        };
        if let Some(entregador) = entregador {
            if tipo != "entrega" {
                return Ok(Some("Retirada não tem entregador."));
            }
            let ativo = db::query!(
                tx,
                "SELECT count(*) FROM entregadores WHERE id = {entregador} AND ativo"
            )
            .scalar::<i64>()
            .await?
            .unwrap_or_default();
            if ativo == 0 {
                return Ok(Some("Escolha um entregador ativo da loja."));
            }
            db::query!(
                tx,
                // Entregador novo, link novo: o link do anterior para de valer.
                "UPDATE vendas
                 SET link_do_entregador = CASE WHEN entregador_id IS DISTINCT FROM {entregador}
                                               THEN gen_random_uuid() ELSE link_do_entregador END,
                     entregador_id = {entregador}, updated_at = now()
                 WHERE id = {venda}"
            )
            .update()
            .await?;
        }
        if avancar {
            let Some(proximo) = proximo_status(&tipo, &status) else {
                return Ok(Some("Este pedido já terminou."));
            };
            db::query!(
                tx,
                "UPDATE vendas SET status_entrega = {proximo},
                        entregue_em = CASE WHEN {proximo} = 'entregue' THEN now() END, updated_at = now()
                 WHERE id = {venda}"
            )
            .update()
            .await?;
            if proximo == "saiu_para_entrega" {
                crate::whatsapp::avisar_status(tx, venda, "saiu").await?;
            }
        }
        Ok(None)
    })
    .await?;
    if let Some(recusa) = recusa {
        invalid!(entregador_id => recusa);
    }
    inertia::flash("aviso", "Entrega atualizada.")?;
    Ok(redirect!(index))
}

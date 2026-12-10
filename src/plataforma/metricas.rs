//! Visão geral da plataforma (H157): números tirados das assinaturas, das cobranças e do retrato de
//! uso, sem abrir dado de loja. Valores em dinheiro só para quem cuida de cobrança.

use laravel::db;
use serde_json::Value;

use crate::tenant::na_plataforma;

/// Dias sem pedido para a loja contar como parada (pesquisa, seção 4: alerta de 3 dias).
pub const DIAS_PARADA: i32 = 3;

pub async fn visao_geral(com_valores: bool) -> laravel::Result<Value> {
    let json = na_plataforma(async |tx| {
        db::query!(
            tx,
            "WITH ultimo AS (
                 SELECT DISTINCT ON (loja_id) loja_id, ultimo_pedido_em
                 FROM uso_das_lojas ORDER BY loja_id, dia DESC),
             pagantes AS (SELECT DISTINCT loja_id FROM cobrancas_da_assinatura WHERE estado = 'paga'),
             vencidas AS (
                 SELECT c.loja_id, c.valor_centavos,
                        (now() AT TIME ZONE 'America/Sao_Paulo')::date - c.vencimento AS dias
                 FROM cobrancas_da_assinatura c WHERE c.estado = 'vencida')
             SELECT jsonb_build_object(
                 'lojas', (SELECT count(*) FROM lojas),
                 'por_estado', (SELECT coalesce(jsonb_object_agg(estado, n), jsonb_build_object())
                                FROM (SELECT coalesce(a.estado, 'sem_assinatura') AS estado, count(*) AS n
                                      FROM lojas l LEFT JOIN assinaturas a ON a.loja_id = l.id
                                      GROUP BY 1) e),
                 'receita_mensal_centavos', (SELECT coalesce(sum(p.preco_centavos), 0)
                                             FROM assinaturas a JOIN planos p ON p.id = a.plano_id
                                             WHERE a.estado IN ('ativa', 'em_atraso', 'restrita')),
                 'pagantes', (SELECT count(*) FROM pagantes),
                 'testes_sem_pagar', (SELECT count(*) FROM assinaturas a
                                      WHERE a.teste_ate < now() AND a.loja_id NOT IN (SELECT loja_id FROM pagantes)),
                 'cancelamentos_no_mes', (SELECT count(*) FROM assinaturas
                                          WHERE estado = 'cancelada'
                                            AND updated_at >= date_trunc('month', now() AT TIME ZONE 'America/Sao_Paulo')),
                 'inadimplencia', (SELECT jsonb_agg(jsonb_build_object('faixa', f.faixa, 'lojas', coalesce(v.lojas, 0),
                                                                       'valor_centavos', coalesce(v.valor, 0)) ORDER BY f.ordem)
                                   FROM (VALUES (1, '1 a 7 dias'), (2, '8 a 14 dias'), (3, '15 a 30 dias'), (4, 'mais de 30 dias'))
                                        AS f(ordem, faixa)
                                   LEFT JOIN (SELECT CASE WHEN dias <= 7 THEN 1 WHEN dias <= 14 THEN 2
                                                          WHEN dias <= 30 THEN 3 ELSE 4 END AS ordem,
                                                     count(DISTINCT loja_id) AS lojas, sum(valor_centavos) AS valor
                                              FROM vencidas GROUP BY 1) v ON v.ordem = f.ordem),
                 'paradas', (SELECT coalesce(jsonb_agg(jsonb_build_object('id', l.id, 'nome', l.nome,
                                    'dias', ((now() AT TIME ZONE 'America/Sao_Paulo')::date
                                             - (u.ultimo_pedido_em AT TIME ZONE 'America/Sao_Paulo')::date))
                                    ORDER BY u.ultimo_pedido_em), jsonb_build_array())
                             FROM lojas l JOIN ultimo u ON u.loja_id = l.id
                             WHERE u.ultimo_pedido_em < now() - make_interval(days => {DIAS_PARADA})
                               AND NOT EXISTS (SELECT 1 FROM assinaturas a
                                               WHERE a.loja_id = l.id AND a.estado IN ('suspensa', 'cancelada'))),
                 'eventos_com_erro', (SELECT count(*) FROM eventos_de_cobranca WHERE erro IS NOT NULL)
             )::text"
        )
        .scalar::<String>()
        .await
    })
    .await?;
    let mut visao: Value = serde_json::from_str(json.as_deref().unwrap_or("{}"))?;
    if !com_valores {
        visao["receita_mensal_centavos"] = Value::Null;
        if let Some(faixas) = visao["inadimplencia"].as_array_mut() {
            for faixa in faixas {
                faixa["valor_centavos"] = Value::Null;
            }
        }
    }
    Ok(visao)
}

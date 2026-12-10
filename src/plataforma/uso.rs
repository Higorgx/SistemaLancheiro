//! Retrato de uso das lojas (H151, D-106). O papel da plataforma não lê vendas (D-10): o trabalho
//! agendado entra em cada loja pelo papel de loja, conta só números e grava o retrato do dia pelo
//! papel da plataforma. A saúde da loja sai desse retrato.

use laravel::db;
use serde::Serialize;

use crate::tenant::{em_loja, na_plataforma};

/// Retrata todas as lojas no dia de hoje menos `dias_atras` (no fuso de São Paulo). De hora em
/// hora com 0; às 4 h com 1, para fechar o dia anterior com tudo o que chegou atrasado.
pub async fn retratar(dias_atras: i32) -> laravel::Result<usize> {
    let lojas = na_plataforma(async |tx| {
        db::query!(
            tx,
            "SELECT coalesce(jsonb_agg(id ORDER BY id), jsonb_build_array())::text FROM lojas"
        )
        .scalar::<String>()
        .await
    })
    .await?;
    let lojas: Vec<i64> = serde_json::from_str(lojas.as_deref().unwrap_or("[]"))?;
    for &loja in &lojas {
        let retrato = em_loja(loja, async |tx| {
            db::query!(
                tx,
                "WITH hoje AS (SELECT (now() AT TIME ZONE 'America/Sao_Paulo')::date - {dias_atras} AS dia),
                      do_dia AS (
                          SELECT canal FROM vendas
                          WHERE (criada_no_aparelho_em AT TIME ZONE 'America/Sao_Paulo')::date = (SELECT dia FROM hoje)
                            AND situacao NOT IN ('cancelada', 'estornada'))
                 SELECT jsonb_build_object(
                     'dia', (SELECT dia FROM hoje),
                     'pedidos', (SELECT count(*) FROM do_dia),
                     'por_canal', (SELECT coalesce(jsonb_object_agg(canal, n), jsonb_build_object())
                                   FROM (SELECT canal, count(*) AS n FROM do_dia GROUP BY canal) c),
                     'ultimo_pedido_em', (SELECT max(criada_no_aparelho_em) FROM vendas),
                     'impressoes_com_falha', (SELECT count(*) FROM documentos_impressao WHERE estado = 'falha'),
                     'whatsapp_conectado', coalesce((SELECT whatsapp_estado = 'conectado' FROM configuracoes_loja), false),
                     'pix_configurado', EXISTS (SELECT 1 FROM chaves_pix),
                     'cidade', (SELECT endereco->>'cidade' FROM configuracoes_loja)
                 )::text"
            )
            .scalar::<String>()
            .await
        })
        .await?;
        na_plataforma(async |tx| {
            db::query!(
                tx,
                "INSERT INTO uso_das_lojas (loja_id, dia, pedidos, por_canal, ultimo_pedido_em,
                     impressoes_com_falha, whatsapp_conectado, pix_configurado, cidade, atualizado_em)
                 SELECT {loja}, (r->>'dia')::date, (r->>'pedidos')::int, r->'por_canal',
                        (r->>'ultimo_pedido_em')::timestamptz, (r->>'impressoes_com_falha')::int,
                        (r->>'whatsapp_conectado')::boolean, (r->>'pix_configurado')::boolean,
                        r->>'cidade', now()
                 FROM (SELECT {retrato}::jsonb AS r) x
                 ON CONFLICT (loja_id, dia) DO UPDATE SET
                     pedidos = EXCLUDED.pedidos, por_canal = EXCLUDED.por_canal,
                     ultimo_pedido_em = EXCLUDED.ultimo_pedido_em,
                     impressoes_com_falha = EXCLUDED.impressoes_com_falha,
                     whatsapp_conectado = EXCLUDED.whatsapp_conectado,
                     pix_configurado = EXCLUDED.pix_configurado, cidade = EXCLUDED.cidade,
                     atualizado_em = now()"
            )
            .statement()
            .await
        })
        .await?;
    }
    Ok(lojas.len())
}

/// Nota de 0 a 100 com os motivos escritos, para a equipe saber onde olhar.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Saude {
    pub nota: u8,
    pub motivos: Vec<String>,
}

/// Pedidos por dia dos últimos 35 dias, o mais antigo primeiro e hoje no fim (posição 34).
/// Pesos da pesquisa (seção 7): uso dos 7 dias contra a média dos 28 anteriores (40), dias com
/// venda na semana (25), impressão sem falha (15), pagamento em dia (10) e chamados (10). Os dois
/// últimos ficam cheios até existirem assinatura (H153) e chamados.
// ponytail: pesos fixos da pesquisa; calibrar com os cancelamentos reais depois de alguns meses.
pub fn saude(pedidos_por_dia: &[i64; 35], dias_sem_pedido: Option<i64>, impressoes_com_falha: i64) -> Saude {
    let mut motivos = Vec::new();
    let semana: i64 = pedidos_por_dia[28..].iter().sum();
    let media_anterior = pedidos_por_dia[..28].iter().sum::<i64>() as f64 / 4.0;

    let uso = if media_anterior == 0.0 {
        if semana > 0 { 40.0 } else { 0.0 }
    } else {
        let razao = semana as f64 / media_anterior;
        if razao < 0.7 {
            motivos.push(format!("pedidos caíram {:.0}% na semana", (1.0 - razao) * 100.0));
        }
        40.0 * razao.min(1.0)
    };
    let dias_com_venda = pedidos_por_dia[28..].iter().filter(|&&n| n > 0).count();
    match dias_sem_pedido {
        None => motivos.push("nenhum pedido ainda".to_string()),
        Some(dias) if dias >= 2 => motivos.push(format!("sem pedido há {dias} dias")),
        _ => {}
    }
    let impressao = if impressoes_com_falha > 0 {
        motivos.push(if impressoes_com_falha == 1 {
            "1 impressão com falha".to_string()
        } else {
            format!("{impressoes_com_falha} impressões com falha")
        });
        0.0
    } else {
        15.0
    };
    let nota = uso + 25.0 * dias_com_venda as f64 / 7.0 + impressao + 10.0 + 10.0;
    Saude {
        nota: nota.round() as u8,
        motivos,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn dias(antes: i64, semana: i64) -> [i64; 35] {
        let mut todos = [antes; 35];
        todos[28..].fill(semana);
        todos
    }

    #[test]
    fn loja_estavel_e_sem_falha_tem_nota_cheia() {
        assert_eq!(
            saude(&dias(10, 10), Some(0), 0),
            Saude {
                nota: 100,
                motivos: vec![]
            }
        );
    }

    #[test]
    fn queda_e_dias_parados_aparecem_nos_motivos() {
        let mut pedidos = dias(10, 0);
        pedidos[28] = 7;
        let saude = saude(&pedidos, Some(6), 2);
        assert_eq!(saude.nota, 28); // 40·0,1 + 25/7 + 0 + 20
        assert_eq!(
            saude.motivos,
            [
                "pedidos caíram 90% na semana",
                "sem pedido há 6 dias",
                "2 impressões com falha"
            ]
        );
    }

    #[test]
    fn loja_nova_sem_pedido_diz_por_que() {
        let saude = saude(&[0; 35], None, 0);
        assert_eq!(saude.nota, 35);
        assert_eq!(saude.motivos, ["nenhum pedido ainda"]);
    }
}

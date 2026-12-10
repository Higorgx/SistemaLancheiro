//! Ações controladas da equipe sobre a assinatura de uma loja (H156, D-112). Cada uma pede motivo,
//! entra na auditoria da plataforma e, como o dono percebe, também na auditoria da loja.

use laravel::db;
use serde_json::json;

use super::{auditar, avisar_a_loja};
use crate::plataforma::assinaturas::recalcular;
use crate::tenant::na_plataforma;

/// Teto de dias de teste dados a mais, somando todas as extensões.
pub const MAXIMO_DE_DIAS_ESTENDIDOS: i64 = 30;

type Resultado = laravel::Result<Result<(), String>>;

/// Estende o teste: só para quem ainda não pagou nenhuma mensalidade. Teste vencido (restrita ou
/// suspensa pela régua) volta a teste.
pub async fn estender_teste(autor: u64, loja: i64, dias: i64, motivo: &str) -> Resultado {
    let feito = na_plataforma(async |tx| {
        let (estendidos, pagou) = db::query!(
            tx,
            "SELECT a.dias_estendidos::bigint,
                    EXISTS (SELECT 1 FROM cobrancas_da_assinatura c WHERE c.loja_id = a.loja_id AND c.estado = 'paga')
             FROM assinaturas a WHERE a.loja_id = {loja}"
        )
        .select_as::<(i64, bool)>()
        .await?
        .pop()
        .ok_or_else(|| laravel::abort(404))?;
        if pagou {
            return Ok(Err("A loja já pagou mensalidade: o teste não volta.".to_string()));
        }
        if estendidos + dias > MAXIMO_DE_DIAS_ESTENDIDOS {
            return Ok(Err(format!(
                "O teste já foi estendido em {estendidos} dias; o máximo somado é {MAXIMO_DE_DIAS_ESTENDIDOS}."
            )));
        }
        db::query!(
            tx,
            "UPDATE assinaturas SET estado = 'teste', em_atraso_desde = NULL, suspensa_manualmente = false,
                 teste_ate = greatest(coalesce(teste_ate, now()), now()) + make_interval(days => {dias}::int),
                 dias_estendidos = dias_estendidos + {dias}::int, updated_at = now()
             WHERE loja_id = {loja}"
        )
        .statement()
        .await?;
        auditar(tx, autor, "teste_estender", Some(loja), motivo, json!({ "dias": dias })).await?;
        Ok(Ok(()))
    })
    .await?;
    if feito.is_ok() {
        avisar_a_loja(
            loja,
            autor,
            "teste_estendido",
            &format!("Teste grátis estendido em {dias} dias: {motivo}"),
        )
        .await?;
    }
    Ok(feito)
}

/// Suspende à mão (fraude ou pedido do dono). Pede o nome da loja digitado, como confirmação.
pub async fn suspender(autor: u64, loja: i64, nome_digitado: &str, motivo: &str) -> Resultado {
    let feito = na_plataforma(async |tx| {
        let nome = db::query!(tx, "SELECT nome FROM lojas WHERE id = {loja}")
            .scalar::<String>()
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        if nome.trim() != nome_digitado.trim() {
            return Ok(Err("Digite o nome da loja exatamente como aparece.".to_string()));
        }
        let mudou = db::query!(
            tx,
            "UPDATE assinaturas SET estado = 'suspensa', suspensa_manualmente = true, updated_at = now()
             WHERE loja_id = {loja} AND estado <> 'cancelada' AND NOT suspensa_manualmente"
        )
        .update()
        .await?;
        if mudou == 0 {
            return Ok(Err("A loja já está suspensa ou cancelada.".to_string()));
        }
        auditar(tx, autor, "loja_suspender", Some(loja), motivo, json!({})).await?;
        Ok(Ok(()))
    })
    .await?;
    if feito.is_ok() {
        avisar_a_loja(
            loja,
            autor,
            "loja_suspensa",
            &format!("Loja suspensa pela plataforma: {motivo}"),
        )
        .await?;
    }
    Ok(feito)
}

/// Reativa à mão: a assinatura fica ativa e o atraso é zerado. O caso normal é o pagamento.
pub async fn reativar(autor: u64, loja: i64, motivo: &str) -> Resultado {
    let feito = na_plataforma(async |tx| {
        let mudou = db::query!(
            tx,
            "UPDATE assinaturas SET estado = 'ativa', em_atraso_desde = NULL, suspensa_manualmente = false,
                 atraso_perdoado_ate = (now() AT TIME ZONE 'America/Sao_Paulo')::date, updated_at = now()
             WHERE loja_id = {loja} AND estado IN ('em_atraso', 'restrita', 'suspensa', 'cancelada')"
        )
        .update()
        .await?;
        if mudou == 0 {
            return Ok(Err(
                "A loja não está em atraso, restrita, suspensa nem cancelada.".to_string()
            ));
        }
        auditar(tx, autor, "loja_reativar", Some(loja), motivo, json!({})).await?;
        Ok(Ok(()))
    })
    .await?;
    if feito.is_ok() {
        avisar_a_loja(
            loja,
            autor,
            "loja_reativada",
            &format!("Loja reativada pela plataforma: {motivo}"),
        )
        .await?;
    }
    Ok(feito)
}

/// Pagamento por fora (Pix direto, dinheiro): quita a cobrança escolhida ou lança uma paga hoje.
/// Fica marcada como manual, e o provedor não a muda mais.
pub async fn pagamento_por_fora(
    autor: u64,
    loja: i64,
    cobranca: Option<i64>,
    valor_centavos: i64,
    motivo: &str,
) -> Resultado {
    let feito = na_plataforma(async |tx| {
        let quitada = match cobranca {
            Some(id) => db::query!(
                tx,
                "UPDATE cobrancas_da_assinatura
                 SET estado = 'paga', manual = true, pago_em = now(), valor_centavos = {valor_centavos}, updated_at = now()
                 WHERE id = {id} AND loja_id = {loja} AND estado IN ('pendente', 'vencida')"
            )
            .update()
            .await?,
            None => db::query!(
                tx,
                "INSERT INTO cobrancas_da_assinatura (loja_id, valor_centavos, vencimento, estado, pago_em, manual)
                 SELECT loja_id, {valor_centavos}, (now() AT TIME ZONE 'America/Sao_Paulo')::date, 'paga', now(), true
                 FROM assinaturas WHERE loja_id = {loja}"
            )
            .update()
            .await?,
        };
        if quitada == 0 {
            return Ok(Err("Cobrança não encontrada ou já quitada.".to_string()));
        }
        recalcular(tx, loja).await?;
        let detalhes = json!({ "cobranca": cobranca, "valor_centavos": valor_centavos });
        auditar(tx, autor, "pagamento_por_fora", Some(loja), motivo, detalhes).await?;
        Ok(Ok(()))
    })
    .await?;
    if feito.is_ok() {
        let valor = format!("{},{:02}", valor_centavos / 100, valor_centavos % 100);
        let texto = format!("Pagamento de R$ {valor} registrado pela plataforma: {motivo}");
        avisar_a_loja(loja, autor, "pagamento_registrado", &texto).await?;
    }
    Ok(feito)
}

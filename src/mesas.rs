//! Mesa opcional (H70 a H73, RF-16): mesas, comandas da mesa ou da pessoa e divisão da conta.
//! Mesa exige conexão (D-07): tudo aqui roda no servidor, sem a fila do aparelho.

use laravel::db::AnyTransaction;
use laravel::str::Uuid;

use crate::acesso::modulos;

/// Com o módulo mesa desligado, as rotas de mesa não existem (H70 CA2).
pub async fn exigir_modulo(loja: i64) -> laravel::Result<()> {
    if modulos(loja).await?.mesa {
        Ok(())
    } else {
        Err(laravel::abort(404))
    }
}

/// Lança itens numa comanda aberta (H71, H72): vira venda com canal mesa ligada à comanda, com a
/// mesa e a pessoa na comanda da cozinha. `Ok(Err(motivo))` não grava nada.
pub async fn lancar(
    loja: i64,
    comanda: i64,
    usuario_id: i64,
    pedido: serde_json::Value,
) -> laravel::Result<Result<String, String>> {
    crate::tenant::em_loja(loja, async |tx| {
        Ok(lancar_na_comanda(tx, loja, comanda, usuario_id, pedido)
            .await?
            .map(|(_, numero)| numero))
    })
    .await
}

/// O lançamento dentro de uma transação já aberta na loja; devolve o UUID e o número da venda.
pub async fn lancar_na_comanda(
    tx: &mut AnyTransaction<'_>,
    loja: i64,
    comanda: i64,
    usuario_id: i64,
    pedido: serde_json::Value,
) -> laravel::Result<Result<(Uuid, String), String>> {
    let Some((mesa, pessoa)) = laravel::db::query!(
        tx,
        "SELECT m.nome, c.pessoa FROM comandas c JOIN mesas m ON m.id = c.mesa_id
         WHERE c.id = {comanda} AND c.fechada_em IS NULL FOR UPDATE OF c"
    )
    .select_as::<(String, Option<String>)>()
    .await?
    .into_iter()
    .next() else {
        return Ok(Err("Esta comanda já foi fechada.".to_string()));
    };
    let mut dados = pedido;
    dados["mesa_ou_comanda"] = serde_json::Value::from(identificacao(&mesa, pessoa.as_deref()));
    let (id, numero) = match crate::vendas::criar_no_servidor(tx, loja, usuario_id, "mesa", "M", dados).await? {
        Ok(criada) => criada,
        Err(motivo) => return Ok(Err(motivo)),
    };
    laravel::db::query!(tx, "UPDATE vendas SET comanda_id = {comanda} WHERE uuid = {id}")
        .update()
        .await?;
    Ok(Ok((id, numero)))
}

/// Comanda da mesa aberta agora, abrindo uma se a mesa está livre (pedido pelo QR Code da mesa).
pub async fn comanda_da_mesa(
    tx: &mut AnyTransaction<'_>,
    loja: i64,
    mesa: i64,
    aberta_por: i64,
) -> laravel::Result<i64> {
    // Sem alvo no ON CONFLICT: vale o índice parcial de uma comanda da mesa aberta por vez.
    laravel::db::query!(
        tx,
        "INSERT INTO comandas (tenant_id, mesa_id, aberta_por, created_at, updated_at)
         VALUES ({loja}, {mesa}, {aberta_por}, now(), now())
         ON CONFLICT DO NOTHING"
    )
    .statement()
    .await?;
    laravel::db::query!(
        tx,
        "SELECT id FROM comandas WHERE mesa_id = {mesa} AND fechada_em IS NULL AND pessoa IS NULL"
    )
    .scalar::<i64>()
    .await?
    .ok_or_else(|| laravel::Error::msg("comanda da mesa não abriu"))
}

/// Divisão igual (H73 CA1): partes que somam o total, os centavos que sobram na primeira.
pub fn dividir_igual(total: i64, pessoas: i64) -> Vec<i64> {
    match crate::financeiro::dividir(total, pessoas) {
        Some((primeira, demais)) => std::iter::once(primeira)
            .chain(std::iter::repeat_n(demais, (pessoas - 1) as usize))
            .collect(),
        None => vec![total],
    }
}

/// Reparte um pagamento pelas vendas em aberto, da mais antiga à mais nova: (venda, quanto paga).
/// Valor acima do que falta não reparte.
pub fn repartir(valor: i64, em_aberto: &[(i64, i64)]) -> Option<Vec<(i64, i64)>> {
    let falta: i64 = em_aberto.iter().map(|(_, falta)| falta).sum();
    if valor <= 0 || valor > falta {
        return None;
    }
    let mut resta = valor;
    let mut partes = Vec::new();
    for &(venda, falta) in em_aberto {
        if resta == 0 {
            break;
        }
        let paga = resta.min(falta);
        if paga > 0 {
            partes.push((venda, paga));
            resta -= paga;
        }
    }
    Some(partes)
}

/// Recebe uma parte da conta (H73 CA3) pelas regras do RF-10, no caixa aberto do aparelho: a parte
/// se reparte pelas vendas em aberto da mesa (ou só da comanda escolhida), cada pedaço registrado
/// como o pagamento do PDV. Quando nada mais falta, as comandas fecham e a mesa fica livre.
/// Devolve se a mesa ficou livre; recusa volta como erro de validação, sem gravar nada.
pub async fn pagar(
    loja: i64,
    mesa: i64,
    comanda: Option<i64>,
    usuario_id: i64,
    qualquer_caixa: bool,
    aparelho: &str,
    parte: crate::pagamentos::Parte,
) -> laravel::Result<bool> {
    use laravel::db;
    use laravel::validation::invalid;

    crate::tenant::em_loja(loja, async |tx| {
        let em_aberto = db::query!(
            tx,
            "SELECT v.id, v.total_centavos - coalesce((SELECT sum(p.valor_centavos) FROM pagamentos p
                                                       WHERE p.venda_id = v.id AND p.revertido_em IS NULL), 0)
             FROM vendas v JOIN comandas c ON c.id = v.comanda_id
             WHERE c.mesa_id = {mesa} AND c.fechada_em IS NULL AND v.situacao = 'pendente'
               AND ({comanda}::int8 IS NULL OR c.id = {comanda})
             ORDER BY v.id"
        )
        .select_as::<(i64, i64)>()
        .await?;
        let falta: i64 = em_aberto.iter().map(|(_, falta)| falta).sum();
        let Some(pedacos) = repartir(parte.valor_centavos, &em_aberto) else {
            invalid!(valor_centavos => format!("Falta pagar {}.", crate::vendas::reais(falta)));
        };
        if parte.forma == "dinheiro" && parte.recebido_centavos.is_some_and(|recebido| recebido < parte.valor_centavos) {
            invalid!(valor_centavos => "O valor recebido em dinheiro não cobre a parte.");
        }
        let troco = parte
            .recebido_centavos
            .map_or(0, |recebido| recebido - parte.valor_centavos)
            .max(0);
        let ultimo = pedacos.len() - 1;
        for (posicao, (venda, valor)) in pedacos.into_iter().enumerate() {
            let uuid = db::query!(tx, "SELECT uuid FROM vendas WHERE id = {venda}")
                .scalar::<laravel::str::Uuid>()
                .await?;
            let recebido = (parte.forma == "dinheiro").then(|| valor + if posicao == ultimo { troco } else { 0 });
            let pedaco = crate::pagamentos::Parte {
                valor_centavos: valor,
                recebido_centavos: recebido,
                ..parte.clone()
            };
            let evento = crate::sincronizacao::EventoDoAparelho {
                id: laravel::str::uuid7(),
                loja,
                tipo: "pagamento_registrado".to_string(),
                aparelho: aparelho.to_string(),
                sequencia: 1,
                criado_em: laravel::time::Timestamp::now(),
                dados: serde_json::json!({ "venda": uuid, "partes": [pedaco] }),
            };
            if let Err(motivo) = crate::pagamentos::registrar(tx, &evento, usuario_id, qualquer_caixa).await? {
                invalid!(valor_centavos => motivo);
            }
        }
        let pendentes = db::query!(
            tx,
            "SELECT count(*) FROM vendas v JOIN comandas c ON c.id = v.comanda_id
             WHERE c.mesa_id = {mesa} AND c.fechada_em IS NULL AND v.situacao = 'pendente'"
        )
        .scalar::<i64>()
        .await?
        .unwrap_or_default();
        if pendentes == 0 {
            db::query!(
                tx,
                "UPDATE comandas SET fechada_em = now(), updated_at = now() WHERE mesa_id = {mesa} AND fechada_em IS NULL"
            )
            .update()
            .await?;
        }
        Ok(pendentes == 0)
    })
    .await
}

/// "Mesa 4" ou "Mesa 4 Ana", no limite de 20 letras da comanda da cozinha.
pub fn identificacao(mesa: &str, pessoa: Option<&str>) -> String {
    let texto = match pessoa {
        Some(pessoa) => format!("Mesa {mesa} {pessoa}"),
        None => format!("Mesa {mesa}"),
    };
    texto.chars().take(20).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn divisao_igual_soma_o_total_com_o_resto_na_primeira() {
        assert_eq!(dividir_igual(10_000, 3), [3_334, 3_333, 3_333]);
        assert_eq!(dividir_igual(10_000, 3).iter().sum::<i64>(), 10_000);
        assert_eq!(dividir_igual(500, 1), [500]);
        assert_eq!(dividir_igual(2, 3), [2]);
    }

    #[test]
    fn pagamento_reparte_da_venda_mais_antiga() {
        assert_eq!(repartir(5_000, &[(10, 7_000), (11, 3_000)]), Some(vec![(10, 5_000)]));
        assert_eq!(
            repartir(8_000, &[(10, 7_000), (11, 3_000)]),
            Some(vec![(10, 7_000), (11, 1_000)])
        );
        assert_eq!(repartir(10_000, &[(10, 0), (11, 10_000)]), Some(vec![(11, 10_000)]));
        assert_eq!(repartir(10_001, &[(10, 7_000), (11, 3_000)]), None);
        assert_eq!(repartir(0, &[(10, 7_000)]), None);
    }

    #[test]
    fn identificacao_cabe_na_comanda() {
        assert_eq!(identificacao("4", None), "Mesa 4");
        assert_eq!(identificacao("4", Some("Ana")), "Mesa 4 Ana");
        assert_eq!(identificacao("Varanda 12", Some("Maria Eduarda")).chars().count(), 20);
    }
}

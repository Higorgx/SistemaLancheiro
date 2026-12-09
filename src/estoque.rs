//! Estoque (F8, RF-12, RF-13). No banco as quantidades são NUMERIC(12,3); no Rust e na tela andam em
//! milésimos da unidade (`i64`), sem ponto flutuante.

use laravel::db::{self, AnyTransaction};

pub const UNIDADES: [&str; 5] = ["un", "kg", "g", "l", "ml"];

/// Maior quantidade que cabe em NUMERIC(12,3): 999.999.999,999.
const MAXIMO: i64 = 999_999_999_999;

/// Lê uma quantidade digitada ("2", "0,150", "1.5") em milésimos. Aceita até três casas decimais e não
/// aceita negativo.
pub fn milesimos(texto: &str) -> Result<i64, String> {
    let invalida = || "Quantidade inválida: use números, como 2 ou 0,150.".to_string();
    let texto = texto.trim().replace(',', ".");
    let (inteira, decimal) = texto.split_once('.').unwrap_or((&texto, ""));
    if inteira.is_empty() && decimal.is_empty()
        || !inteira.chars().all(|c| c.is_ascii_digit())
        || !decimal.chars().all(|c| c.is_ascii_digit())
    {
        return Err(invalida());
    }
    if decimal.len() > 3 {
        return Err("Use no máximo três casas decimais.".to_string());
    }
    if inteira.len() > 9 {
        return Err(invalida());
    }
    let inteira: i64 = if inteira.is_empty() {
        0
    } else {
        inteira.parse().map_err(|_| invalida())?
    };
    let decimal: i64 = format!("{decimal:0<3}").parse().map_err(|_| invalida())?;
    let total = inteira * 1000 + decimal;
    if total > MAXIMO {
        return Err(invalida());
    }
    Ok(total)
}

/// O custo médio anda em décimos de milésimo de centavo: `NUMERIC(14,4)` de centavos no banco.
pub const ESCALA_DO_CUSTO: i64 = 10_000;

/// Custo médio ponderado depois de uma entrada (RF-12 CA4). Saldo e entrada em milésimos; custos na
/// `ESCALA_DO_CUSTO`, o da entrada por unidade do insumo. Com saldo zerado ou negativo (venda sem
/// internet abaixo de zero, H55) o custo antigo não pesa: vale o da entrada.
pub fn custo_medio(saldo: i64, custo_atual: i64, entrada: i64, custo_da_entrada: i64) -> i64 {
    if saldo <= 0 {
        return custo_da_entrada;
    }
    let soma = saldo as i128 * custo_atual as i128 + entrada as i128 * custo_da_entrada as i128;
    let total = (saldo + entrada) as i128;
    ((soma + total / 2) / total) as i64
}

/// Baixa os insumos da venda pela ficha técnica (H55, RF-13 CA1): a do produto, a de cada opção
/// escolhida e, no combo, a dos produtos fixos e dos produtos escolhidos. A venda nunca é bloqueada
/// por estoque (arquitetura 8.6): o saldo pode ficar negativo, e a tela Insumos mostra o alerta.
/// Os insumos são travados em ordem de id, para duas vendas ao mesmo tempo não se travarem.
pub async fn baixar_venda(
    tx: &mut AnyTransaction<'_>,
    loja: i64,
    venda_id: i64,
    usuario_id: i64,
) -> laravel::Result<()> {
    let baixas = db::query!(
        tx,
        "SELECT i.id, f.insumo_id, (sum(f.quantidade * f.vezes) * i.quantidade * 1000)::bigint
         FROM itens_da_venda i
         CROSS JOIN LATERAL (
             SELECT insumo_id, quantidade, 1 AS vezes FROM itens_da_ficha WHERE produto_id = i.produto_id
             UNION ALL
             SELECT f.insumo_id, f.quantidade, c.quantidade FROM itens_do_combo c
             JOIN itens_da_ficha f ON f.produto_id = c.produto_id WHERE c.combo_id = i.produto_id
             UNION ALL
             SELECT f.insumo_id, f.quantidade, 1 FROM jsonb_array_elements(i.opcoes) e
             JOIN itens_da_ficha f ON f.opcao_id = (e ->> 'id')::bigint
             UNION ALL
             SELECT f.insumo_id, f.quantidade, 1 FROM jsonb_array_elements(i.opcoes) e
             JOIN opcoes o ON o.id = (e ->> 'id')::bigint
             JOIN itens_da_ficha f ON f.produto_id = o.produto_id
         ) f
         WHERE i.venda_id = {venda_id}
         GROUP BY i.id, f.insumo_id, i.quantidade
         ORDER BY f.insumo_id, i.id"
    )
    .select_as::<(i64, i64, i64)>()
    .await?;
    for (item, insumo, quantidade) in baixas {
        let movimento = Movimento {
            insumo,
            tipo: "venda",
            quantidade: -quantidade,
            venda: Some((venda_id, item)),
            auditoria_id: None,
            motivo: None,
            inventario_id: None,
            usuario_id,
        };
        movimentar(tx, loja, movimento).await?;
    }
    Ok(())
}

/// Insumo que falta para um pedido: quanto o pedido gasta além do saldo.
#[derive(Debug, serde::Serialize, db::FromRow)]
pub struct Falta {
    pub insumo: String,
    pub unidade: String,
    pub falta_milesimos: i64,
}

/// O que falta no estoque para um pedido ainda não vendido (H58), pela mesma ficha da baixa
/// (`baixar_venda`). `pedido` é JSON: `[{"produto_id", "quantidade", "opcoes": [id]}]`.
pub async fn faltas(tx: &mut AnyTransaction<'_>, pedido: &str) -> laravel::Result<Vec<Falta>> {
    db::query!(
        tx,
        "WITH pedido AS (
             SELECT (e ->> 'produto_id')::bigint AS produto_id, (e ->> 'quantidade')::int AS quantidade,
                    coalesce(e -> 'opcoes', '[]'::jsonb) AS opcoes
             FROM jsonb_array_elements({pedido}::jsonb) e
         ), precisa AS (
             SELECT f.insumo_id, sum(f.quantidade * f.vezes * p.quantidade) AS total
             FROM pedido p
             CROSS JOIN LATERAL (
                 SELECT insumo_id, quantidade, 1 AS vezes FROM itens_da_ficha WHERE produto_id = p.produto_id
                 UNION ALL
                 SELECT f.insumo_id, f.quantidade, c.quantidade FROM itens_do_combo c
                 JOIN itens_da_ficha f ON f.produto_id = c.produto_id WHERE c.combo_id = p.produto_id
                 UNION ALL
                 SELECT f.insumo_id, f.quantidade, 1 FROM jsonb_array_elements_text(p.opcoes) AS e (id)
                 JOIN itens_da_ficha f ON f.opcao_id = e.id::bigint
                 UNION ALL
                 SELECT f.insumo_id, f.quantidade, 1 FROM jsonb_array_elements_text(p.opcoes) AS e (id)
                 JOIN opcoes o ON o.id = e.id::bigint
                 JOIN itens_da_ficha f ON f.produto_id = o.produto_id
             ) f
             GROUP BY f.insumo_id
         )
         SELECT s.nome AS insumo, s.unidade, ((x.total - s.saldo) * 1000)::bigint AS falta_milesimos
         FROM precisa x JOIN insumos s ON s.id = x.insumo_id
         WHERE x.total > s.saldo
         ORDER BY lower(s.nome)"
    )
    .select_as::<Falta>()
    .await
}

/// Devolve ao estoque o que a venda baixou, na proporção das unidades revertidas de cada item
/// (RF-24 CA4): `itens` traz (item, unidades revertidas). Usa a baixa gravada, não a ficha de agora.
pub async fn reverter_venda(
    tx: &mut AnyTransaction<'_>,
    loja: i64,
    venda_id: i64,
    itens: &[(i64, i32)],
    auditoria_id: i64,
    usuario_id: i64,
) -> laravel::Result<()> {
    let baixas = db::query!(
        tx,
        "SELECT m.item_da_venda_id, m.insumo_id, (-sum(m.quantidade) * 1000)::bigint, i.quantidade
         FROM movimentos_de_estoque m JOIN itens_da_venda i ON i.id = m.item_da_venda_id
         WHERE m.venda_id = {venda_id} AND m.tipo = 'venda'
         GROUP BY m.item_da_venda_id, m.insumo_id, i.quantidade
         ORDER BY m.insumo_id, m.item_da_venda_id"
    )
    .select_as::<(i64, i64, i64, i32)>()
    .await?;
    for (item, insumo, baixado, vendidos) in baixas {
        let unidades: i32 = itens.iter().filter(|(id, _)| *id == item).map(|(_, n)| *n).sum();
        // A baixa do item é a da unidade vezes a quantidade: a divisão é exata.
        let volta = baixado * i64::from(unidades) / i64::from(vendidos);
        if volta != 0 {
            let movimento = Movimento {
                insumo,
                tipo: "reversao_de_venda",
                quantidade: volta,
                venda: Some((venda_id, item)),
                auditoria_id: Some(auditoria_id),
                motivo: None,
                inventario_id: None,
                usuario_id,
            };
            movimentar(tx, loja, movimento).await?;
        }
    }
    Ok(())
}

/// Uma linha de `movimentos_de_estoque`. Quantidade em milésimos, com sinal: saída negativa.
pub struct Movimento<'a> {
    pub insumo: i64,
    pub tipo: &'a str,
    pub quantidade: i64,
    /// Venda e item, na baixa e na reversão.
    pub venda: Option<(i64, i64)>,
    pub auditoria_id: Option<i64>,
    /// Obrigatório na perda e no ajuste (H56).
    pub motivo: Option<&'a str>,
    /// Inventário que gerou o ajuste (H57).
    pub inventario_id: Option<i64>,
    pub usuario_id: i64,
}

/// Soma a quantidade ao saldo do insumo e grava o movimento com o saldo de antes, que devolve. O
/// `UPDATE` trava a linha do insumo até o fim da transação.
pub async fn movimentar(tx: &mut AnyTransaction<'_>, loja: i64, movimento: Movimento<'_>) -> laravel::Result<i64> {
    let Movimento {
        insumo,
        tipo,
        quantidade,
        venda,
        auditoria_id,
        motivo,
        inventario_id,
        usuario_id,
    } = movimento;
    let (venda_id, item) = (venda.map(|(venda, _)| venda), venda.map(|(_, item)| item));
    let anterior = db::query!(
        tx,
        "UPDATE insumos SET saldo = saldo + {quantidade}::numeric / 1000, updated_at = now()
         WHERE id = {insumo} RETURNING (saldo * 1000)::bigint - {quantidade}"
    )
    .scalar::<i64>()
    .await?
    .ok_or_else(|| laravel::Error::msg("insumo do movimento sumiu"))?;
    db::query!(
        tx,
        "INSERT INTO movimentos_de_estoque (tenant_id, insumo_id, tipo, quantidade, saldo_anterior, venda_id,
                                            item_da_venda_id, auditoria_id, motivo, inventario_id, usuario_id,
                                            custo_unitario_centavos, created_at, updated_at)
         VALUES ({loja}, {insumo}, {tipo}, {quantidade}::numeric / 1000, {anterior}::numeric / 1000, {venda_id},
                 {item}, {auditoria_id}, {motivo}, {inventario_id}, {usuario_id},
                 -- A reversão devolve pelo custo da baixa original, não pelo custo médio de hoje (CMV, H89).
                 coalesce((SELECT o.custo_unitario_centavos FROM movimentos_de_estoque o
                           WHERE {tipo} = 'reversao_de_venda' AND o.tipo = 'venda' AND o.venda_id = {venda_id}
                             AND o.item_da_venda_id = {item} AND o.insumo_id = {insumo}
                           ORDER BY o.id LIMIT 1),
                          (SELECT custo_medio_centavos FROM insumos WHERE id = {insumo})), now(), now())"
    )
    .insert()
    .await?;
    Ok(anterior)
}

/// Quantidade para mensagem: 2500 em kg vira "2,5 kg"; -1000 em un, "-1 un".
pub fn por_extenso(milesimos: i64, unidade: &str) -> String {
    let sinal = if milesimos < 0 { "-" } else { "" };
    let (inteira, decimal) = (milesimos.abs() / 1000, milesimos.abs() % 1000);
    let decimal = format!("{decimal:03}");
    let decimal = decimal.trim_end_matches('0');
    if decimal.is_empty() {
        format!("{sinal}{inteira} {unidade}")
    } else {
        format!("{sinal}{inteira},{decimal} {unidade}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quantidade_digitada_vira_milesimos() {
        assert_eq!(milesimos("2"), Ok(2000));
        assert_eq!(milesimos("0,150"), Ok(150));
        assert_eq!(milesimos(" 1.5 "), Ok(1500));
        assert_eq!(milesimos(",25"), Ok(250));
        assert_eq!(milesimos("0"), Ok(0));
        assert_eq!(milesimos("999999999,999"), Ok(999_999_999_999));
    }

    #[test]
    fn quantidade_fora_do_formato_e_recusada() {
        for texto in ["", "-1", "1,2,3", "abc", "1e3", "1000000000"] {
            assert!(milesimos(texto).is_err(), "{texto:?}");
        }
        assert_eq!(
            milesimos("0,1234"),
            Err("Use no máximo três casas decimais.".to_string())
        );
    }

    #[test]
    fn custo_medio_pondera_saldo_e_entrada() {
        let reais = |centavos: i64| centavos * ESCALA_DO_CUSTO;
        // 10 kg a R$ 20,00 + 5 kg a R$ 26,00 = R$ 22,00 o kg.
        assert_eq!(custo_medio(10_000, reais(2000), 5_000, reais(2600)), reais(2200));
        // Primeira entrada: vale o custo dela.
        assert_eq!(custo_medio(0, 0, 3_000, reais(1250)), reais(1250));
        // Saldo negativo não puxa o custo: vale o da entrada.
        assert_eq!(custo_medio(-2_000, reais(900), 5_000, reais(1000)), reais(1000));
        // 3 un a R$ 1,00 + 1 un a R$ 2,00 = R$ 1,25; 1 un a R$ 1,00 + 2 un a R$ 1,00 + 1 centavo arredonda.
        assert_eq!(custo_medio(3_000, reais(100), 1_000, reais(200)), reais(125));
        assert_eq!(custo_medio(1_000, reais(100), 2_000, reais(101)), 1_006_667);
        // Quantidade fracionada: 0,250 kg a R$ 40,00 + 0,750 kg a R$ 48,00 = R$ 46,00.
        assert_eq!(custo_medio(250, reais(4000), 750, reais(4800)), reais(4600));
    }

    #[test]
    fn quantidade_por_extenso() {
        assert_eq!(por_extenso(2500, "kg"), "2,5 kg");
        assert_eq!(por_extenso(-1000, "un"), "-1 un");
        assert_eq!(por_extenso(150, "kg"), "0,15 kg");
        assert_eq!(por_extenso(0, "l"), "0 l");
    }
}

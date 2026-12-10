use laravel::db::{self, AnyTransaction};

// Quanto dura o estoque (H144): consumo médio por dia dos últimos 14 dias (vendas menos reversões,
// mais perdas), num lugar só para Insumos e Compras. Roda com o papel de quem chama, então a RLS vale.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE FUNCTION lancheiro_consumo_por_dia(insumo bigint) RETURNS numeric
         LANGUAGE sql STABLE AS $$
             SELECT greatest(coalesce(-sum(quantidade), 0), 0) / 14
             FROM movimentos_de_estoque
             WHERE insumo_id = insumo AND tipo IN ('venda', 'reversao_de_venda', 'perda')
               AND created_at > now() - interval '14 days'
         $$;"
    )
    .unprepared()
    .await?;
    Ok(())
}

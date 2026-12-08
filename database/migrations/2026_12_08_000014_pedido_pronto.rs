use laravel::db::{self, AnyTransaction};

// Fila da cozinha (H34, RF-02 CA3): pedido sem `pronta_em` está na fila; "Pronto" preenche.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE vendas ADD COLUMN pronta_em timestamptz;
        CREATE INDEX vendas_fila_da_cozinha_index ON vendas (tenant_id, criada_no_aparelho_em) WHERE pronta_em IS NULL;"
    )
    .unprepared()
    .await?;

    Ok(())
}

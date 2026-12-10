use laravel::db::{self, AnyTransaction};

// Compra a prazo gera a conta a pagar (H117): a conta guarda a compra de origem, uma só por compra,
// para a compra mostrar a conta e a conta mostrar a compra.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE contas ADD COLUMN compra_id bigint,
             ADD FOREIGN KEY (tenant_id, compra_id) REFERENCES compras (tenant_id, id);
         CREATE UNIQUE INDEX contas_uma_por_compra ON contas (tenant_id, compra_id) WHERE compra_id IS NOT NULL;"
    )
    .unprepared()
    .await?;
    Ok(())
}

use laravel::db::{self, AnyTransaction};

// Acerto do entregador (revisão da Fase 17): conta pela hora em que a entrega foi feita, não pela
// hora do pedido. As já entregues ficam com a última alteração da venda.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE vendas ADD COLUMN entregue_em timestamptz;
         UPDATE vendas SET entregue_em = updated_at WHERE status_entrega = 'entregue';"
    )
    .unprepared()
    .await?;
    Ok(())
}

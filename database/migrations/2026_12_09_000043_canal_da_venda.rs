use laravel::db::{self, AnyTransaction};

// Canal da venda (H66, RF-15 CA3): o pedido do cardápio digital entra no mesmo fluxo da venda do
// balcão e fica marcado pelo canal.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE vendas ADD COLUMN canal varchar(12) NOT NULL DEFAULT 'balcao'
            CHECK (canal IN ('balcao', 'cardapio'));"
    )
    .unprepared()
    .await?;

    Ok(())
}

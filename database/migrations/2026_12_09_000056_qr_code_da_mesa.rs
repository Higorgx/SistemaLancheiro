use laravel::db::{self, AnyTransaction};

// QR Code da mesa: o cliente sentado lê e pede pelo cardápio, e o pedido cai na comanda da mesa.
// O código é aleatório, e não o id da mesa, para ninguém de fora mandar pedido para a mesa 3.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE mesas ADD COLUMN codigo uuid NOT NULL DEFAULT gen_random_uuid();
         CREATE UNIQUE INDEX mesas_codigo ON mesas (codigo);"
    )
    .unprepared()
    .await?;
    Ok(())
}

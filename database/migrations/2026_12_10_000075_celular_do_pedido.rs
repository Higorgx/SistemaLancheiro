use laravel::db::{self, AnyTransaction};

// Celular do pedido do cardápio (H149, D-66): o cliente informa com DDD, na entrega ou na retirada,
// e o status vai pelo WhatsApp se esse número já falou com a loja ou é cliente com pedido anterior.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(tx, "ALTER TABLE vendas ADD COLUMN celular_do_cliente varchar(20);")
        .unprepared()
        .await?;
    Ok(())
}

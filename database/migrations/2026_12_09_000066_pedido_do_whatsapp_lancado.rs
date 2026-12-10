use laravel::db::{self, AnyTransaction};

// Pedido pendente do WhatsApp lançado no PDV (H119): a venda marca o pendente como lançado, ligado a
// ela, uma vez só.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE pedidos_whatsapp DROP CONSTRAINT pedidos_whatsapp_estado_check;
         ALTER TABLE pedidos_whatsapp ADD CONSTRAINT pedidos_whatsapp_estado_check
             CHECK (estado IN ('criado', 'pendente', 'lancado'));"
    )
    .unprepared()
    .await?;
    Ok(())
}

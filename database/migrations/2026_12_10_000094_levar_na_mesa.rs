use laravel::db::{self, AnyTransaction};

// Retirada no cardápio (pedido do usuário, 2026-12-10): o cliente escolhe retirar no balcão ou
// receber na mesa. Com mesa, a loja leva o pedido até ela; o número fica na venda.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(tx, "ALTER TABLE vendas ADD COLUMN levar_na_mesa varchar(20)")
        .unprepared()
        .await?;
    Ok(())
}

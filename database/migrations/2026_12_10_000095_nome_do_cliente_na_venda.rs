use laravel::db::{self, AnyTransaction};

// Retirada do cardápio no painel de senhas (pedido do usuário, 2026-12-10): o cliente sem cadastro
// diz o nome, e o painel chama por ele. Com cadastro, a venda liga ao cliente pelo telefone.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(tx, "ALTER TABLE vendas ADD COLUMN nome_do_cliente varchar(80)")
        .unprepared()
        .await?;
    Ok(())
}

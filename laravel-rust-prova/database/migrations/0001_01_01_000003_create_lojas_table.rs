use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("lojas", |table| {
            table.id();
            table.string("public_id").unique();
            table.string("nome");
            table.timestamps();
        })
        .await
}

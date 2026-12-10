use laravel::db::{self, AnyTransaction};

// Foto e ingredientes do produto: o cliente vê no cardápio e a cozinha vê no detalhe do item.
// A foto guarda só o caminho no disco público; o arquivo fica fora do banco.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE produtos
             ADD COLUMN ingredientes varchar(300),
             ADD COLUMN foto varchar(200);"
    )
    .unprepared()
    .await?;
    Ok(())
}

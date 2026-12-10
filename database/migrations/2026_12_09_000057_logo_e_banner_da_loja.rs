use laravel::db::{self, AnyTransaction};

// Logo e banner da loja, que abrem o cardápio digital. Só o caminho no disco público.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE configuracoes_loja
             ADD COLUMN logo varchar(200),
             ADD COLUMN banner varchar(200);"
    )
    .unprepared()
    .await?;
    Ok(())
}

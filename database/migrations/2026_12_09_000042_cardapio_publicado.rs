use laravel::db::{self, AnyTransaction};

// Cardápio digital (H64, RF-15 CA1): só aparece no link público depois de publicado pela loja.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE configuracoes_loja ADD COLUMN cardapio_publicado boolean NOT NULL DEFAULT false;"
    )
    .unprepared()
    .await?;

    Ok(())
}

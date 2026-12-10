use laravel::db::{self, AnyTransaction};

// Ações controladas da equipe (H156, D-112): dias de teste dados a mais, com teto, para a ficha
// mostrar quanto já foi estendido.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE assinaturas ADD COLUMN dias_estendidos integer NOT NULL DEFAULT 0
             CHECK (dias_estendidos BETWEEN 0 AND 30);"
    )
    .unprepared()
    .await?;
    Ok(())
}

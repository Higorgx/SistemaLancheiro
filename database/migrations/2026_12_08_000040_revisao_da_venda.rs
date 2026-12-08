use laravel::db::{self, AnyTransaction};

// Venda aceita pelo catálogo usado, mas com o catálogo de agora diferente (H61, arquitetura 8.6):
// preço mudou ou produto desativado durante a queda. O texto diz o que conferir; nulo é venda sem
// revisão pendente.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE vendas ADD COLUMN revisao text CHECK (revisao IS NULL OR length(revisao) BETWEEN 1 AND 4000);"
    )
    .unprepared()
    .await?;

    Ok(())
}

use laravel::db::{self, AnyTransaction};

// Abertura da loja (H180, D-109): automática pelos horários (como já era) ou manual, pelo botão.
// As lojas que já existem continuam na automática.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE configuracoes_loja
             ADD COLUMN abertura varchar(10) NOT NULL DEFAULT 'automatica'
                 CHECK (abertura IN ('automatica', 'manual')),
             ADD COLUMN aberta_agora boolean NOT NULL DEFAULT false"
    )
    .unprepared()
    .await?;
    Ok(())
}

use laravel::db::{self, AnyTransaction};

// Segundo fator opcional (H25, RNF-12). O segredo TOTP fica cifrado com a chave da aplicação; o
// último passo usado impede repetir o mesmo código.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE users
            ADD COLUMN totp_segredo text,
            ADD COLUMN totp_ultimo_passo bigint;"
    )
    .unprepared()
    .await?;

    Ok(())
}

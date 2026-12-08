use laravel::db::{self, AnyTransaction};

// Perfis personalizados (H22, RF-19 CA2, RN-04). Perfil padrão segue a matriz pela chave e ignora
// `permissoes`; perfil criado pela loja usa a lista. O limite de desconto é percentual inteiro.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE perfis
            ADD COLUMN permissoes jsonb NOT NULL DEFAULT '[]',
            ADD COLUMN limite_desconto smallint CHECK (limite_desconto BETWEEN 0 AND 100);"
    )
    .unprepared()
    .await?;

    Ok(())
}

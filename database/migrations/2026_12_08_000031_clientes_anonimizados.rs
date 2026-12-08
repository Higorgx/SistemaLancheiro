use laravel::db::{self, AnyTransaction};

// Exclusão dos dados do cliente (H50, RNF-10): o cliente é anonimizado, não apagado, para as vendas
// continuarem (obrigação fiscal). Anonimizado fica sem telefone e sem documento.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE clientes ADD COLUMN anonimizado_em timestamptz;
        ALTER TABLE clientes ALTER COLUMN telefone DROP NOT NULL;
        ALTER TABLE clientes ADD CONSTRAINT clientes_telefone_ou_anonimizado
            CHECK (telefone IS NOT NULL OR anonimizado_em IS NOT NULL);"
    )
    .unprepared()
    .await?;

    Ok(())
}

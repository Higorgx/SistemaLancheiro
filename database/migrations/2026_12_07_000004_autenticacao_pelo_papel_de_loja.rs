use laravel::db::{self, AnyTransaction};

// O guard de sessão do framework usa a conexão padrão (papel de loja): no logout troca o
// remember_token e no login pode refazer o hash da senha. Só essas colunas podem mudar.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "GRANT UPDATE (password, remember_token, updated_at) ON users TO lancheiro_app_loja"
    )
    .statement()
    .await?;

    Ok(())
}

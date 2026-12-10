use laravel::db::{self, AnyTransaction};

// Administrador da plataforma (início da F15): tabela própria, fora de `users`, para nenhum
// caminho de cadastro ou de edição de usuário da loja conseguir marcar alguém como administrador.
// Só o comando `admin:criar` grava aqui.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE administradores_da_plataforma (
            usuario_id bigint PRIMARY KEY REFERENCES users (id) ON DELETE CASCADE,
            created_at timestamptz NOT NULL DEFAULT now()
        );
        GRANT SELECT, INSERT ON administradores_da_plataforma TO lancheiro_app_plataforma;"
    )
    .unprepared()
    .await?;
    Ok(())
}

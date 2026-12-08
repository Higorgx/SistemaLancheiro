use laravel::db::AnyTransaction;

// Papéis de banco da aplicação (D-10). O dono das tabelas roda as migrations; a aplicação
// conecta como lancheiro_app_loja ou lancheiro_app_plataforma. Senhas e LOGIN ficam em
// scripts/preparar-banco.sh, nunca em migration.
const COMANDOS: &[&str] = &[
    r#"DO $$
    BEGIN
        IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'lancheiro_app_loja') THEN
            CREATE ROLE lancheiro_app_loja NOLOGIN NOINHERIT;
        END IF;
        IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'lancheiro_app_plataforma') THEN
            CREATE ROLE lancheiro_app_plataforma NOLOGIN NOINHERIT;
        END IF;
    END
    $$"#,
    "GRANT USAGE ON SCHEMA public TO lancheiro_app_loja, lancheiro_app_plataforma",
    "GRANT SELECT, INSERT, UPDATE, DELETE
        ON sessions, cache, cache_locks, jobs, job_batches, job_batch_jobs, failed_jobs
        TO lancheiro_app_loja, lancheiro_app_plataforma",
    "GRANT SELECT, INSERT, UPDATE, DELETE ON users TO lancheiro_app_plataforma",
    "GRANT SELECT ON users TO lancheiro_app_loja",
    "GRANT USAGE, SELECT ON ALL SEQUENCES IN SCHEMA public TO lancheiro_app_loja, lancheiro_app_plataforma",
];

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    for comando in COMANDOS {
        tx.query(*comando).statement().await?;
    }

    Ok(())
}

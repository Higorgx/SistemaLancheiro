use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

/// Conexão de loja (padrão) e conexão de plataforma com papéis de banco distintos (D-10).
/// Sem `PLATFORM_DATABASE_URL` (testes), a plataforma usa a conexão padrão com `SET LOCAL ROLE` (D-13).
/// Nome da conexão do papel `lancheiro_app_plataforma`.
pub const CONEXAO_PLATAFORMA: &str = "plataforma";

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    let platform_url: String = env.get("PLATFORM_DATABASE_URL").unwrap_or_default();
    if !platform_url.is_empty() {
        database.add_connection(CONEXAO_PLATAFORMA, ConnectionConfig::new(platform_url));
    }

    database.apply_env(env);

    database
}

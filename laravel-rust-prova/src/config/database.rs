use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    let platform_url: String = env.get("PLATFORM_DATABASE_URL").unwrap_or_default();
    if !platform_url.is_empty() {
        database.add_connection("platform", ConnectionConfig::new(platform_url));
    }

    database.apply_env(env);

    database
}

#![allow(dead_code)]

use app::models::{Loja, Perfil, User};
use app::tenant::{em_loja, na_plataforma};
use laravel::db;
use laravel::model::create;

pub async fn criar_loja(nome: &str) -> laravel::Result<Loja> {
    let nome = nome.to_string();
    na_plataforma(async move |_| create!(Loja { nome: nome }).await).await
}

pub async fn criar_perfil(loja_id: i64, nome: &str) -> laravel::Result<Perfil> {
    let nome = nome.to_string();
    em_loja(loja_id, async move |_| {
        create!(Perfil {
            tenant_id: loja_id,
            nome: nome,
            chave: None::<String>,
        })
        .await
    })
    .await
}

pub async fn criar_usuario() -> laravel::Result<User> {
    User::factory().create().await
}

/// Tabelas do esquema público com coluna `tenant_id`, lidas do catálogo do PostgreSQL.
pub async fn tabelas_com_tenant() -> laravel::Result<Vec<String>> {
    let linhas = db::query!(
        "SELECT c.relname::text AS nome
         FROM pg_class c
         JOIN pg_namespace n ON n.oid = c.relnamespace
         JOIN pg_attribute a ON a.attrelid = c.oid AND a.attname = 'tenant_id' AND NOT a.attisdropped
         WHERE n.nspname = 'public' AND c.relkind IN ('r', 'p')
         ORDER BY 1"
    )
    .select()
    .await?;

    linhas.iter().map(|linha| linha.try_get::<String>("nome")).collect()
}

/// Roda `sql` com o papel de loja e sem loja definida; devolve o erro do banco.
pub async fn erro_como_loja_sem_tenant(sql: &'static str) -> String {
    db::transaction(async |tx| {
        db::query!(tx, "SET LOCAL ROLE lancheiro_app_loja").statement().await?;
        tx.query(sql).select().await?;
        Ok(())
    })
    .await
    .expect_err("a consulta deveria falhar")
    .to_string()
}

pub fn erro_de_rls(mensagem: &str) -> bool {
    mensagem.contains("row-level security") || mensagem.contains("segurança por linha")
}

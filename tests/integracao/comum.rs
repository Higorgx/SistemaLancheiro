#![allow(dead_code)]

use app::models::{Loja, Perfil, User};
use app::tenant::{em_loja, na_plataforma};
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;

pub async fn criar_loja(nome: &str) -> laravel::Result<Loja> {
    let nome = nome.to_string();
    na_plataforma(async move |_| create!(Loja { nome: nome }).await).await
}

/// Perfil com o nome de um perfil padrão ganha a chave dele (e as permissões da matriz); outro nome
/// vira perfil criado pela loja, sem chave.
pub async fn criar_perfil(loja_id: i64, nome: &str) -> laravel::Result<Perfil> {
    let chave = app::models::PERFIS_PADRAO
        .iter()
        .find(|(_, padrao)| *padrao == nome)
        .map(|(chave, _)| chave.to_string());
    let nome = nome.to_string();
    em_loja(loja_id, async move |_| {
        create!(Perfil {
            tenant_id: loja_id,
            nome: nome,
            chave: chave,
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

/// Usuário com a senha `senha-forte-123`.
pub async fn criar_usuario_com_senha(nome: &str, email: &str) -> laravel::Result<User> {
    create!(User::factory() {
        name: nome,
        email: email,
        password: "senha-forte-123",
    })
    .await
}

/// Cria um perfil na loja e vincula o usuário a ela com esse perfil.
pub async fn vincular(usuario: &User, loja_id: i64, perfil: &str) -> laravel::Result<()> {
    let perfil = criar_perfil(loja_id, perfil).await?;
    let usuario_id = usuario.id as i64;
    em_loja(loja_id, async |_| {
        create!(app::models::Vinculo {
            tenant_id: loja_id,
            usuario_id: usuario_id,
            perfil_id: perfil.id,
        })
        .await
    })
    .await?;
    Ok(())
}

/// Envia uma venda de um refrigerante (R$ 7,00) com o cliente informado e devolve o resultado.
pub async fn vender(
    app: &laravel::Application,
    sessao: &laravel::testing::TestResponse,
    loja: i64,
    uuid: &str,
    numero: &str,
    cliente: Option<i64>,
) -> serde_json::Value {
    let catalogo: serde_json::Value = {
        let resposta = app.get("/sync/catalogo").with_cookies_from(sessao).await;
        resposta.assert_ok();
        resposta.json()
    };
    let refri = catalogo["produtos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|produto| produto["nome"] == "Refrigerante lata")
        .and_then(|produto| produto["id"].as_i64())
        .unwrap();
    let evento = serde_json::json!({
        "id": uuid,
        "loja": loja,
        "tipo": "venda_criada",
        "aparelho": "A1B2",
        "sequencia": 1,
        "criado_em": "2026-12-08T12:00:00-03:00",
        "dados": {
            "numero": numero,
            "catalogo_versao": catalogo["versao"],
            "total_centavos": 700,
            "itens": [{ "produto_id": refri, "quantidade": 1, "preco_centavos": 700 }],
            "cliente_id": cliente,
        },
    });
    let resposta = app
        .post("/sync/eventos")
        .with_cookies_from(sessao)
        .json(&serde_json::json!({ "eventos": [evento] }))
        .await;
    resposta.assert_ok();
    resposta.json()[0].clone()
}

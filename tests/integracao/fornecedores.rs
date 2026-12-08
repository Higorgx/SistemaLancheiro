// H53: fornecedores (RF-12 CA2). Proprietário e Gerente cadastram com nome, documento opcional e
// contato; vendedor e contador não acessam (D-47).

use app::seeders::SENHA_DEMONSTRACAO;
use app::tenant::{em_loja, na_plataforma};
use laravel::db;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn entrar(app: &Application, email: &str) -> TestResponse {
    app.post("/login")
        .form([("email", email), ("password", SENHA_DEMONSTRACAO)])
        .await
}

async fn loja(nome: &str) -> laravel::Result<i64> {
    let nome = nome.to_string();
    Ok(na_plataforma(async move |tx| {
        db::query!(tx, "SELECT id FROM lojas WHERE nome = {nome}")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("loja"))
}

async fn enviar(app: &Application, sessao: &TestResponse, url: &str, dados: Value) -> TestResponse {
    let pedido = if url == "/fornecedores" {
        app.post(url)
    } else {
        app.put(url)
    };
    pedido
        .with_cookies_from(sessao)
        .header("referer", "/fornecedores")
        .json(&dados)
        .await
}

async fn fornecedores(loja: i64) -> laravel::Result<Vec<(i64, String, Option<String>, String)>> {
    em_loja(loja, async |tx| {
        db::query!(tx, "SELECT id, nome, documento, contato FROM fornecedores ORDER BY id")
            .select_as::<(i64, String, Option<String>, String)>()
            .await
    })
    .await
}

// CA1: Proprietário e Gerente cadastram fornecedor com nome, documento opcional e contato; vendedor
// não acessa.
#[laravel::test]
async fn proprietario_e_gerente_cadastram_fornecedor(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;

    enviar(
        &app,
        &dono,
        "/fornecedores",
        json!({ "nome": " Padaria Central ", "documento": "11.222.333/0001-81", "contato": "(11) 3333-4444" }),
    )
    .await
    .assert_redirect_to("/fornecedores");
    enviar(
        &app,
        &gerente,
        "/fornecedores",
        json!({ "nome": "Açougue do Bairro", "contato": "Seu Antônio" }),
    )
    .await
    .assert_redirect_to("/fornecedores");
    app.get("/fornecedores")
        .with_cookies_from(&gerente)
        .await
        .assert_inertia()
        .component("Fornecedores/Index")
        .has_count("fornecedores", 2)
        .equals("fornecedores.0.nome", "Açougue do Bairro")
        .equals("fornecedores.0.documento", Value::Null)
        .equals("fornecedores.0.contato", "Seu Antônio")
        .equals("fornecedores.1.nome", "Padaria Central")
        .equals("fornecedores.1.documento", "11222333000181")
        .equals("fornecedores.1.contato", "(11) 3333-4444");

    enviar(&app, &gerente, "/fornecedores", json!({ "nome": "", "contato": "x" }))
        .await
        .assert_invalid_messages(&[("nome", "Informe o nome do fornecedor.")]);
    enviar(
        &app,
        &gerente,
        "/fornecedores",
        json!({ "nome": "Hortifruti", "contato": " " }),
    )
    .await
    .assert_invalid_messages(&[("contato", "Informe o contato: telefone, e-mail ou nome de quem atende.")]);
    enviar(
        &app,
        &gerente,
        "/fornecedores",
        json!({ "nome": "Hortifruti", "documento": "111.111.111-11", "contato": "x" }),
    )
    .await
    .assert_invalid_messages(&[("documento", "CPF ou CNPJ inválido: confira os números.")]);
    enviar(
        &app,
        &gerente,
        "/fornecedores",
        json!({ "nome": "padaria CENTRAL", "contato": "x" }),
    )
    .await
    .assert_invalid_messages(&[("nome", "Já existe um fornecedor com esse nome.")]);
    assert_eq!(fornecedores(ze).await?.len(), 2);

    let padaria = fornecedores(ze).await?[0].0;
    enviar(
        &app,
        &dono,
        &format!("/fornecedores/{padaria}"),
        json!({ "nome": "Padaria Central Ltda", "documento": "", "contato": "pedidos@padaria.test" }),
    )
    .await
    .assert_redirect_to("/fornecedores");
    assert_eq!(
        fornecedores(ze).await?[0],
        (
            padaria,
            "Padaria Central Ltda".to_string(),
            None,
            "pedidos@padaria.test".to_string()
        )
    );

    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    app.get("/fornecedores")
        .with_cookies_from(&vendedor)
        .await
        .assert_forbidden();
    enviar(
        &app,
        &vendedor,
        "/fornecedores",
        json!({ "nome": "Bebidas", "contato": "x" }),
    )
    .await
    .assert_forbidden();
    enviar(
        &app,
        &vendedor,
        &format!("/fornecedores/{padaria}"),
        json!({ "nome": "Bebidas", "contato": "x" }),
    )
    .await
    .assert_forbidden();

    let contador = entrar(&app, "contador@lancheiro.test").await;
    let contador = app
        .post("/lojas/ativa")
        .with_cookies_from(&contador)
        .form([("loja_id", ze.to_string())])
        .await;
    app.get("/fornecedores")
        .with_cookies_from(&contador)
        .await
        .assert_forbidden();

    let dono_do_centro = entrar(&app, "proprietario@hamburgueriacentro.test").await;
    enviar(
        &app,
        &dono_do_centro,
        &format!("/fornecedores/{padaria}"),
        json!({ "nome": "Invasão", "contato": "x" }),
    )
    .await
    .assert_not_found();
    app.get("/fornecedores")
        .with_cookies_from(&dono_do_centro)
        .await
        .assert_inertia()
        .has_count("fornecedores", 0);
    assert_eq!(fornecedores(ze).await?[0].1, "Padaria Central Ltda");
    Ok(())
}

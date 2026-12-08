// H44: pareamento do agente de impressão (RF-06, RF-18, D-08). O gerente gera um código de uso único;
// o agente troca o código por token; o servidor guarda só o hash; token revogado deixa de funcionar.

use crate::comum;

use app::impressao::hash_do_segredo;
use app::seeders::SENHA_DEMONSTRACAO;
use app::tenant::{em_loja, na_plataforma};
use laravel::db;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

async fn entrar(app: &Application, email: &str) -> TestResponse {
    app.post("/login")
        .form([("email", email), ("password", SENHA_DEMONSTRACAO)])
        .await
}

async fn loja_do_ze() -> laravel::Result<i64> {
    Ok(na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM lojas WHERE nome = 'Lancheria do Zé'")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("loja"))
}

/// Gera o código pela tela, como o gerente, e lê o código que aparece uma vez.
async fn gerar_codigo(app: &Application, sessao: &TestResponse, nome: &str) -> String {
    let resposta = app
        .post("/codigos-de-pareamento")
        .with_cookies_from(sessao)
        .json(&json!({ "nome": nome }))
        .await;
    resposta.assert_redirect_to("/impressoras");
    let pagina = app
        .get("/impressoras")
        .with_cookies_from(&resposta)
        .await
        .assert_inertia();
    pagina.page().flash["codigo_pareamento"]
        .as_str()
        .expect("o código aparece uma vez na tela")
        .to_string()
}

async fn trocar(app: &Application, codigo: &str) -> TestResponse {
    app.post("/agente/pareamento").json(&json!({ "codigo": codigo })).await
}

// CA1: o gerente gera o código; o agente troca por token e o token entra; o código vale uma vez;
// código vencido não serve; o banco guarda só o hash; vendedor não gera código.
#[laravel::test]
async fn codigo_de_uso_unico_vira_token(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = loja_do_ze().await?;
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    let codigo = gerar_codigo(&app, &gerente, "Caixa 1").await;
    let (prefixo, segredo) = codigo.split_once('-').unwrap();
    assert_eq!(prefixo, loja.to_string());

    let guardado = em_loja(loja, async |tx| {
        db::query!(tx, "SELECT codigo_hash, nome FROM codigos_de_pareamento")
            .select_as::<(String, String)>()
            .await
    })
    .await?;
    assert_eq!(guardado, vec![(hash_do_segredo(segredo), "Caixa 1".to_string())]);
    assert!(!guardado[0].0.contains(segredo), "só o hash fica no banco");

    let resposta = trocar(&app, &codigo).await;
    resposta.assert_status(201);
    let token = resposta.json()["token"].as_str().unwrap().to_string();
    app.get("/agente/documentos").token(&token).await.assert_ok();
    let agentes = em_loja(loja, async |tx| {
        db::query!(tx, "SELECT nome, segredo_hash FROM agentes_impressao")
            .select_as::<(String, String)>()
            .await
    })
    .await?;
    let segredo_do_token = token.splitn(3, '.').nth(2).unwrap();
    assert_eq!(
        agentes,
        vec![("Caixa 1".to_string(), hash_do_segredo(segredo_do_token))]
    );

    trocar(&app, &codigo).await.assert_invalid(&["codigo"]);
    trocar(&app, &format!("{loja}-errado"))
        .await
        .assert_invalid(&["codigo"]);
    trocar(&app, "sem-loja").await.assert_invalid(&["codigo"]);

    let vencido = gerar_codigo(&app, &gerente, "Caixa 2").await;
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE codigos_de_pareamento SET expira_em = now() - interval '1 minute' WHERE usado_em IS NULL"
        )
        .update()
        .await
    })
    .await?;
    trocar(&app, &vencido).await.assert_invalid_messages(&[(
        "codigo",
        "Código de pareamento inválido, já usado ou vencido. Gere outro na tela Impressoras.",
    )]);

    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    app.post("/codigos-de-pareamento")
        .with_cookies_from(&vendedor)
        .json(&json!({ "nome": "Caixa 3" }))
        .await
        .assert_forbidden();
    Ok(())
}

// CA2: token revogado deixa de funcionar; só quem cuida das impressoras revoga; agente de outra loja
// não é alcançado.
#[laravel::test]
async fn token_revogado_deixa_de_funcionar(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = loja_do_ze().await?;
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    let codigo = gerar_codigo(&app, &gerente, "Caixa 1").await;
    let token = trocar(&app, &codigo).await.json()["token"]
        .as_str()
        .unwrap()
        .to_string();
    app.get("/agente/documentos").token(&token).await.assert_ok();
    let agente = em_loja(loja, async |tx| {
        db::query!(tx, "SELECT id FROM agentes_impressao WHERE nome = 'Caixa 1'")
            .scalar::<i64>()
            .await
    })
    .await?
    .unwrap();
    app.get("/impressoras")
        .with_cookies_from(&gerente)
        .await
        .assert_inertia()
        .has_count("agentes", 1)
        .equals("agentes.0.nome", "Caixa 1");

    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    app.delete(&format!("/agentes/{agente}"))
        .with_cookies_from(&vendedor)
        .await
        .assert_forbidden();
    app.get("/agente/documentos").token(&token).await.assert_ok();

    let (_, token_de_fora) =
        app::impressao::criar_agente(comum::criar_loja("Hamburgueria Centro").await?.id, "Outro").await?;
    let de_fora: i64 = token_de_fora.split('.').nth(1).unwrap().parse().unwrap();
    app.delete(&format!("/agentes/{de_fora}"))
        .with_cookies_from(&gerente)
        .await
        .assert_not_found();
    app.get("/agente/documentos").token(&token_de_fora).await.assert_ok();
    // O código só se liga a agente da própria loja (chave estrangeira composta).
    let ligacao = em_loja(loja, async |tx| {
        db::query!(tx, "UPDATE codigos_de_pareamento SET agente_id = {de_fora}")
            .update()
            .await
    })
    .await;
    assert!(
        matches!(&ligacao, Err(erro) if db::is_foreign_key_violation(erro)),
        "{ligacao:?}"
    );

    app.delete(&format!("/agentes/{agente}"))
        .with_cookies_from(&gerente)
        .await
        .assert_redirect_to("/impressoras");
    app.get("/agente/documentos").token(&token).await.assert_unauthorized();
    app.get("/impressoras")
        .with_cookies_from(&gerente)
        .await
        .assert_inertia()
        .has_count("agentes", 0);
    Ok(())
}

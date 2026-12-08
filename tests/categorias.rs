// H26: categorias do catálogo (RF-12 CA1). O CA2 (categoria com produto não sai) é testado em
// tests/produtos.rs, com a tabela de produtos da H27 (D-30).

mod comum;

use app::seeders::{CATEGORIAS_DO_ZE, SENHA_DEMONSTRACAO};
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

async fn loja(nome: &str) -> laravel::Result<i64> {
    let nome = nome.to_string();
    Ok(na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM lojas WHERE nome = {nome}")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("loja"))
}

/// Nomes das categorias da loja, na ordem.
async fn nomes(loja: i64) -> laravel::Result<Vec<String>> {
    em_loja(loja, async |tx| {
        let linhas = db::query!(tx, "SELECT nome FROM categorias ORDER BY ordem, id")
            .select()
            .await?;
        linhas.iter().map(|linha| linha.try_get::<String>("nome")).collect()
    })
    .await
}

async fn id_da(loja: i64, nome: &str) -> laravel::Result<i64> {
    let nome = nome.to_string();
    Ok(em_loja(loja, async |tx| {
        db::query!(tx, "SELECT id FROM categorias WHERE nome = {nome}")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("categoria"))
}

// CA1: Proprietário e Gerente criam, editam, ordenam e excluem categoria vazia.
#[laravel::test]
async fn proprietario_e_gerente_criam_editam_e_ordenam(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    assert_eq!(nomes(ze).await?, CATEGORIAS_DO_ZE);

    for (email, nova) in [
        ("proprietario@lancheriadoze.test", "Combos"),
        ("gerente@lancheriadoze.test", "Açaí"),
    ] {
        let sessao = entrar(&app, email).await;
        app.post("/categorias")
            .with_cookies_from(&sessao)
            .json(&json!({ "nome": format!("  {nova}  ") }))
            .await
            .assert_redirect_to("/categorias");
    }
    assert_eq!(
        nomes(ze).await?,
        ["Lanches", "Porções", "Bebidas", "Sobremesas", "Combos", "Açaí"]
    );

    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    // Nome repetido e vazio são recusados.
    app.post("/categorias")
        .with_cookies_from(&gerente)
        .json(&json!({ "nome": "Lanches" }))
        .await
        .assert_invalid(&["nome"]);
    app.post("/categorias")
        .with_cookies_from(&gerente)
        .json(&json!({ "nome": "" }))
        .await
        .assert_invalid(&["nome"]);

    let acai = id_da(ze, "Açaí").await?;
    app.put(&format!("/categorias/{acai}"))
        .with_cookies_from(&gerente)
        .json(&json!({ "nome": "Açaí e sorvete" }))
        .await
        .assert_redirect_to("/categorias");

    // Ordem nova: Açaí primeiro, Lanches por último.
    let mut ids = Vec::new();
    for nome in [
        "Açaí e sorvete",
        "Porções",
        "Bebidas",
        "Sobremesas",
        "Combos",
        "Lanches",
    ] {
        ids.push(id_da(ze, nome).await?);
    }
    app.put("/categorias/ordem")
        .with_cookies_from(&gerente)
        .json(&json!({ "ids": ids }))
        .await
        .assert_redirect_to("/categorias");
    assert_eq!(
        nomes(ze).await?,
        [
            "Açaí e sorvete",
            "Porções",
            "Bebidas",
            "Sobremesas",
            "Combos",
            "Lanches"
        ]
    );

    let combos = id_da(ze, "Combos").await?;
    app.delete(&format!("/categorias/{combos}"))
        .with_cookies_from(&gerente)
        .await
        .assert_redirect_to("/categorias");
    assert!(!nomes(ze).await?.contains(&"Combos".to_string()));

    app.get("/categorias")
        .with_cookies_from(&gerente)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Categorias/Index")
        .equals("pode_editar", true)
        .has_count("categorias", 5);

    Ok(())
}

// CA1: Vendedor e Contador só veem; qualquer alteração recebe 403 e nada muda.
#[laravel::test]
async fn vendedor_e_contador_so_veem(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let lanches = id_da(ze, "Lanches").await?;

    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let contador = entrar(&app, "contador@lancheiro.test").await;
    let contador = app
        .post("/lojas/ativa")
        .with_cookies_from(&contador)
        .form([("loja_id", ze.to_string())])
        .await;

    for sessao in [&vendedor, &contador] {
        app.get("/categorias")
            .with_cookies_from(sessao)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("pode_editar", false)
            .has_count("categorias", 4);
        app.post("/categorias")
            .with_cookies_from(sessao)
            .json(&json!({ "nome": "Intrusa" }))
            .await
            .assert_forbidden();
        app.put(&format!("/categorias/{lanches}"))
            .with_cookies_from(sessao)
            .json(&json!({ "nome": "Mudada" }))
            .await
            .assert_forbidden();
        app.put("/categorias/ordem")
            .with_cookies_from(sessao)
            .json(&json!({ "ids": [lanches] }))
            .await
            .assert_forbidden();
        app.delete(&format!("/categorias/{lanches}"))
            .with_cookies_from(sessao)
            .await
            .assert_forbidden();
    }
    assert_eq!(nomes(ze).await?, CATEGORIAS_DO_ZE);

    Ok(())
}

// Cruzamento: categoria de outra loja não é editada, ordenada nem excluída (404 e nada muda).
#[laravel::test]
async fn categoria_de_outra_loja_nao_e_tocada(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let centro = loja("Hamburgueria Centro").await?;
    let lanches_do_ze = id_da(ze, "Lanches").await?;
    let gerente_centro = entrar(&app, "gerente@hamburgueriacentro.test").await;

    app.get("/categorias")
        .with_cookies_from(&gerente_centro)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("categorias", 0);
    app.put(&format!("/categorias/{lanches_do_ze}"))
        .with_cookies_from(&gerente_centro)
        .json(&json!({ "nome": "Invadida" }))
        .await
        .assert_not_found();
    app.delete(&format!("/categorias/{lanches_do_ze}"))
        .with_cookies_from(&gerente_centro)
        .await
        .assert_not_found();
    // A última categoria: se o pedido passasse, ela iria para o topo e a ordem do Zé mudaria.
    let sobremesas_do_ze = id_da(ze, "Sobremesas").await?;
    app.put("/categorias/ordem")
        .with_cookies_from(&gerente_centro)
        .json(&json!({ "ids": [sobremesas_do_ze] }))
        .await
        .assert_redirect_to("/categorias");

    assert_eq!(nomes(ze).await?, CATEGORIAS_DO_ZE);
    assert!(nomes(centro).await?.is_empty());

    Ok(())
}

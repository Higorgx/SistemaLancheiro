// H27: produtos com categoria, preço e disponibilidade (RF-12 CA1). Também o CA2 da H26 (D-30):
// categoria com produto não pode ser excluída.

mod comum;

use app::seeders::{PRODUTOS_DO_ZE, SENHA_DEMONSTRACAO};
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

async fn categoria(loja: i64, nome: &str) -> laravel::Result<i64> {
    let nome = nome.to_string();
    Ok(em_loja(loja, async |tx| {
        db::query!(tx, "SELECT id FROM categorias WHERE nome = {nome}")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("categoria"))
}

/// Categoria, preço e disponibilidade do produto com esse nome, se existir.
async fn produto(loja: i64, nome: &str) -> laravel::Result<Option<(i64, i64, bool)>> {
    let nome = nome.to_string();
    em_loja(loja, async |tx| {
        let linha = db::query!(
            tx,
            "SELECT categoria_id, preco_centavos, disponivel FROM produtos WHERE nome = {nome}"
        )
        .select()
        .await?;
        linha
            .first()
            .map(|linha| {
                Ok((
                    linha.try_get::<i64>("categoria_id")?,
                    linha.try_get::<i64>("preco_centavos")?,
                    linha.try_get::<bool>("disponivel")?,
                ))
            })
            .transpose()
    })
    .await
}

async fn total_de_produtos(loja: i64) -> laravel::Result<i64> {
    Ok(em_loja(loja, async |tx| {
        db::query!(tx, "SELECT count(*) FROM produtos").scalar::<i64>().await
    })
    .await?
    .unwrap_or(0))
}

// CA1: produto exige categoria da loja, nome e preço maior ou igual a zero.
#[laravel::test]
async fn produto_exige_categoria_nome_e_preco(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let lanches = categoria(ze, "Lanches").await?;
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    let antes = total_de_produtos(ze).await?;

    app.post("/produtos")
        .with_cookies_from(&gerente)
        .json(&json!({ "categoria_id": lanches, "nome": "  X-Tudo  ", "preco_centavos": 3900, "disponivel": true }))
        .await
        .assert_redirect_to("/produtos");
    assert_eq!(produto(ze, "X-Tudo").await?, Some((lanches, 3900, true)));

    // Brinde de preço zero vale.
    app.post("/produtos")
        .with_cookies_from(&gerente)
        .json(&json!({ "categoria_id": lanches, "nome": "Sachê de ketchup", "preco_centavos": 0, "disponivel": true }))
        .await
        .assert_redirect_to("/produtos");

    app.post("/produtos")
        .with_cookies_from(&gerente)
        .json(&json!({ "nome": "", "preco_centavos": -1, "disponivel": true }))
        .await
        .assert_invalid(&["categoria_id", "nome", "preco_centavos"]);
    app.post("/produtos")
        .with_cookies_from(&gerente)
        .json(
            &json!({ "categoria_id": 999_999_999, "nome": "Sem categoria", "preco_centavos": 100, "disponivel": true }),
        )
        .await
        .assert_invalid(&["categoria_id"]);
    app.post("/produtos")
        .with_cookies_from(&gerente)
        .json(&json!({ "categoria_id": lanches, "nome": "X-Burger", "preco_centavos": 100, "disponivel": true }))
        .await
        .assert_invalid(&["nome"]);
    assert_eq!(total_de_produtos(ze).await?, antes + 2);

    let pagina = app
        .get("/produtos")
        .with_cookies_from(&gerente)
        .await
        .assert_ok()
        .assert_inertia();
    pagina
        .component("Produtos/Index")
        .equals("pode_editar", true)
        .has_count("produtos", PRODUTOS_DO_ZE.len() + 1 + 2) // + o combo do seeder e os dois criados aqui
        .has_count("categorias", 4);

    // Vendedor vê, mas não cria nem altera.
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    app.get("/produtos")
        .with_cookies_from(&vendedor)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("pode_editar", false);
    app.post("/produtos")
        .with_cookies_from(&vendedor)
        .json(&json!({ "categoria_id": lanches, "nome": "Intruso", "preco_centavos": 1, "disponivel": true }))
        .await
        .assert_forbidden();
    assert_eq!(produto(ze, "Intruso").await?, None);

    Ok(())
}

// CA2: produto pode ficar indisponível para venda, e volta a ficar disponível.
#[laravel::test]
async fn produto_fica_indisponivel_e_volta(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let lanches = categoria(ze, "Lanches").await?;
    let porcoes = categoria(ze, "Porções").await?;
    let ze_dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    let (_, _, disponivel) = produto(ze, "X-Bacon").await?.expect("X-Bacon do seeder");
    assert!(disponivel);
    let id = em_loja(ze, async |tx| {
        db::query!(tx, "SELECT id FROM produtos WHERE nome = 'X-Bacon'")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("id");

    app.put(&format!("/produtos/{id}"))
        .with_cookies_from(&ze_dono)
        .json(&json!({ "categoria_id": lanches, "nome": "X-Bacon", "preco_centavos": 3300, "disponivel": false }))
        .await
        .assert_redirect_to(&format!("/produtos/{id}/editar"));
    assert_eq!(produto(ze, "X-Bacon").await?, Some((lanches, 3300, false)));

    app.put(&format!("/produtos/{id}"))
        .with_cookies_from(&ze_dono)
        .json(&json!({ "categoria_id": porcoes, "nome": "X-Bacon", "preco_centavos": 3300, "disponivel": true }))
        .await
        .assert_redirect_to(&format!("/produtos/{id}/editar"));
    assert_eq!(produto(ze, "X-Bacon").await?, Some((porcoes, 3300, true)));

    // O Painel conta os produtos da loja: os do seeder e o combo de exemplo.
    app.get("/")
        .with_cookies_from(&ze_dono)
        .await
        .assert_inertia()
        .load_deferred_props()
        .await
        .equals("situacao.produtos", PRODUTOS_DO_ZE.len() + 1);

    Ok(())
}

// CA3: produto apontando para categoria de outra loja é recusado, ao criar e ao alterar; produto
// de outra loja não é alterado.
#[laravel::test]
async fn categoria_ou_produto_de_outra_loja_e_recusado(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let centro = loja("Hamburgueria Centro").await?;
    let lanches_do_ze = categoria(ze, "Lanches").await?;
    let gerente_centro = entrar(&app, "gerente@hamburgueriacentro.test").await;

    app.post("/categorias")
        .with_cookies_from(&gerente_centro)
        .json(&json!({ "nome": "Burgers" }))
        .await
        .assert_redirect_to("/categorias");
    let burgers = categoria(centro, "Burgers").await?;

    app.post("/produtos")
        .with_cookies_from(&gerente_centro)
        .json(
            &json!({ "categoria_id": lanches_do_ze, "nome": "Clandestino", "preco_centavos": 100, "disponivel": true }),
        )
        .await
        .assert_invalid(&["categoria_id"]);
    assert_eq!(produto(centro, "Clandestino").await?, None);

    app.post("/produtos")
        .with_cookies_from(&gerente_centro)
        .json(&json!({ "categoria_id": burgers, "nome": "Smash", "preco_centavos": 2900, "disponivel": true }))
        .await
        .assert_redirect_to("/produtos");
    let smash = em_loja(centro, async |tx| {
        db::query!(tx, "SELECT id FROM produtos WHERE nome = 'Smash'")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("Smash");
    app.put(&format!("/produtos/{smash}"))
        .with_cookies_from(&gerente_centro)
        .json(&json!({ "categoria_id": lanches_do_ze, "nome": "Smash", "preco_centavos": 2900, "disponivel": true }))
        .await
        .assert_invalid(&["categoria_id"]);
    assert_eq!(produto(centro, "Smash").await?, Some((burgers, 2900, true)));

    let x_burger = em_loja(ze, async |tx| {
        db::query!(tx, "SELECT id FROM produtos WHERE nome = 'X-Burger'")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("X-Burger");
    app.put(&format!("/produtos/{x_burger}"))
        .with_cookies_from(&gerente_centro)
        .json(&json!({ "categoria_id": burgers, "nome": "Roubado", "preco_centavos": 1, "disponivel": true }))
        .await
        .assert_not_found();
    assert_eq!(produto(ze, "X-Burger").await?, Some((lanches_do_ze, 2500, true)));

    Ok(())
}

// H26 CA2 (D-30): categoria com produto não pode ser excluída; vazia pode.
#[laravel::test]
async fn categoria_com_produto_nao_e_excluida(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let sobremesas = categoria(ze, "Sobremesas").await?;
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;

    app.delete(&format!("/categorias/{sobremesas}"))
        .with_cookies_from(&gerente)
        .await
        .assert_invalid(&["categoria"]);
    assert_eq!(categoria(ze, "Sobremesas").await?, sobremesas);
    assert!(produto(ze, "Pudim").await?.is_some());

    // Sem produtos, a mesma categoria sai.
    em_loja(ze, async |tx| {
        db::query!(tx, "DELETE FROM produtos WHERE categoria_id = {sobremesas}")
            .delete()
            .await
    })
    .await?;
    app.delete(&format!("/categorias/{sobremesas}"))
        .with_cookies_from(&gerente)
        .await
        .assert_redirect_to("/categorias");
    let restantes = em_loja(ze, async |tx| {
        db::query!(tx, "SELECT count(*) FROM categorias WHERE id = {sobremesas}")
            .scalar::<i64>()
            .await
    })
    .await?;
    assert_eq!(restantes, Some(0));

    Ok(())
}

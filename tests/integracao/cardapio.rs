// H64: publicar cardápio por link e QR (RF-15 CA1). O link usa o identificador público da loja e
// mostra só os produtos disponíveis dela; identificador inexistente ou cardápio fora do ar, 404.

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

/// Id e identificador público da loja.
async fn loja(nome: &str) -> laravel::Result<(i64, String)> {
    let nome = nome.to_string();
    Ok(na_plataforma(async move |tx| {
        db::query!(tx, "SELECT id, public_id::text FROM lojas WHERE nome = {nome}")
            .select_as::<(i64, String)>()
            .await
    })
    .await?
    .remove(0))
}

// CA1: gerente publica; o link e o QR usam o identificador público. Vendedor não publica.
#[laravel::test]
async fn gerente_publica_o_cardapio_pelo_link_da_loja(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (_, public_id) = loja("Lancheria do Zé").await?;

    app.get(&format!("/cardapio/{public_id}")).await.assert_not_found();

    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    app.put("/cardapio-digital")
        .with_cookies_from(&vendedor)
        .json(&json!({ "publicado": true }))
        .await
        .assert_forbidden();

    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    app.put("/cardapio-digital")
        .with_cookies_from(&gerente)
        .header("referer", "/cardapio-digital")
        .json(&json!({ "publicado": true }))
        .await
        .assert_redirect();
    let pagina = app
        .get("/cardapio-digital")
        .with_cookies_from(&gerente)
        .await
        .assert_inertia();
    pagina.component("CardapioDigital/Edit").equals("publicado", true);
    let link = pagina
        .prop("link")
        .and_then(|valor| valor.as_str())
        .unwrap()
        .to_string();
    assert!(link.ends_with(&format!("/cardapio/{public_id}")), "{link}");

    app.get(&format!("/cardapio/{public_id}"))
        .await
        .assert_inertia()
        .component("Cardapio/Show")
        .equals("loja", "Lancheria do Zé");

    app.put("/cardapio-digital")
        .with_cookies_from(&gerente)
        .json(&json!({ "publicado": false }))
        .await
        .assert_redirect();
    app.get(&format!("/cardapio/{public_id}")).await.assert_not_found();
    Ok(())
}

// CA2: só produtos disponíveis da própria loja; identificador inexistente responde 404.
#[laravel::test]
async fn cardapio_mostra_so_produtos_disponiveis_da_loja(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, public_id) = loja("Lancheria do Zé").await?;
    let (centro, _) = loja("Hamburgueria Centro").await?;
    let indisponivel = em_loja(ze, async |tx| {
        db::query!(tx, "UPDATE configuracoes_loja SET cardapio_publicado = true")
            .update()
            .await?;
        db::query!(
            tx,
            "UPDATE produtos SET disponivel = false WHERE id = (SELECT min(id) FROM produtos) RETURNING id"
        )
        .scalar::<i64>()
        .await
    })
    .await?
    .expect("produto");
    let da_outra = em_loja(centro, async |tx| {
        db::query!(tx, "SELECT id FROM produtos").select_as::<(i64,)>().await
    })
    .await?;

    let pagina = app.get(&format!("/cardapio/{public_id}")).await.assert_inertia();
    let produtos = pagina.prop("catalogo.produtos").cloned().unwrap();
    let ids: Vec<i64> = produtos
        .as_array()
        .unwrap()
        .iter()
        .map(|produto| produto["id"].as_i64().unwrap())
        .collect();
    assert!(!ids.is_empty());
    assert!(!ids.contains(&indisponivel));
    assert!(da_outra.iter().all(|(id,)| !ids.contains(id)));
    assert!(
        produtos
            .as_array()
            .unwrap()
            .iter()
            .all(|produto| produto["disponivel"] == true)
    );

    app.get("/cardapio/00000000-0000-0000-0000-000000000000")
        .await
        .assert_not_found();
    app.get("/cardapio/nao-e-uuid").await.assert_not_found();
    Ok(())
}

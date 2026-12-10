// Foto e ingredientes do produto: a loja cadastra, o cliente vê no cardápio e a cozinha no pedido.

use app::seeders::SENHA_DEMONSTRACAO;
use app::tenant::{em_loja, na_plataforma};
use laravel::db;
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

async fn entrar(app: &Application, email: &str) -> TestResponse {
    app.post("/login")
        .form([("email", email), ("password", SENHA_DEMONSTRACAO)])
        .await
}

/// Loja do Zé com o cardápio publicado: (loja, identificador público, X-Burger com id, categoria e preço).
async fn ze() -> laravel::Result<(i64, String, (i64, i64, i64))> {
    let (loja, public_id) = na_plataforma(async |tx| {
        db::query!(
            tx,
            "SELECT id, public_id::text FROM lojas WHERE nome = 'Lancheria do Zé'"
        )
        .select_as::<(i64, String)>()
        .await
    })
    .await?
    .remove(0);
    let produto = em_loja(loja, async |tx| {
        db::query!(tx, "UPDATE configuracoes_loja SET cardapio_publicado = true")
            .update()
            .await?;
        db::query!(
            tx,
            "SELECT id, categoria_id, preco_centavos FROM produtos WHERE nome = 'X-Burger'"
        )
        .select_as::<(i64, i64, i64)>()
        .await
    })
    .await?
    .remove(0);
    Ok((loja, public_id, produto))
}

async fn caminho_da_foto(loja: i64, produto: i64) -> laravel::Result<Option<String>> {
    Ok(em_loja(loja, async |tx| {
        db::query!(tx, "SELECT foto FROM produtos WHERE id = {produto}")
            .select_as::<(Option<String>,)>()
            .await
    })
    .await?
    .remove(0)
    .0)
}

/// O produto como o cardápio público entrega.
async fn no_cardapio(app: &Application, public_id: &str, produto: i64) -> serde_json::Value {
    let pagina = app.get(&format!("/cardapio/{public_id}")).await.assert_inertia();
    pagina
        .prop("catalogo.produtos")
        .and_then(|produtos| produtos.as_array().cloned())
        .unwrap()
        .into_iter()
        .find(|item| item["id"] == produto)
        .expect("produto no cardápio")
}

#[laravel::test]
async fn ingredientes_aparecem_no_cardapio(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (_, public_id, (produto, categoria, preco)) = ze().await?;
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;

    app.put(&format!("/produtos/{produto}"))
        .with_cookies_from(&gerente)
        .json(&json!({
            "categoria_id": categoria, "nome": "X-Burger", "preco_centavos": preco, "disponivel": true,
            "ingredientes": "  Pão, carne 150 g, queijo  ",
        }))
        .await
        .assert_redirect();
    assert_eq!(
        no_cardapio(&app, &public_id, produto).await["ingredientes"],
        "Pão, carne 150 g, queijo"
    );

    app.put(&format!("/produtos/{produto}"))
        .with_cookies_from(&gerente)
        .json(&json!({
            "categoria_id": categoria, "nome": "X-Burger", "preco_centavos": preco, "disponivel": true,
            "ingredientes": "x".repeat(301),
        }))
        .await
        .assert_invalid(&["ingredientes"]);

    app.put(&format!("/produtos/{produto}"))
        .with_cookies_from(&gerente)
        .json(&json!({
            "categoria_id": categoria, "nome": "X-Burger", "preco_centavos": preco, "disponivel": true,
            "ingredientes": "   ",
        }))
        .await
        .assert_redirect();
    assert!(no_cardapio(&app, &public_id, produto).await["ingredientes"].is_null());
    Ok(())
}

#[laravel::test]
async fn foto_do_produto_troca_e_sai_do_disco(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let disco = storage::fake("public")?;
    let (loja, public_id, (produto, _, _)) = ze().await?;
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;

    app.post(&format!("/produtos/{produto}/foto"))
        .with_cookies_from(&gerente)
        .attach("foto", Attachment::fake_image("lanche.png", 640, 480))
        .await
        .assert_redirect();
    let primeira = caminho_da_foto(loja, produto).await?.expect("foto gravada");
    assert!(primeira.starts_with(&format!("produtos/{loja}/")), "{primeira}");
    disco.assert_exists(&primeira).await;
    assert_eq!(
        no_cardapio(&app, &public_id, produto).await["foto_url"],
        format!("/storage/{primeira}")
    );

    // Trocar apaga o arquivo antigo.
    app.post(&format!("/produtos/{produto}/foto"))
        .with_cookies_from(&gerente)
        .attach("foto", Attachment::fake_image("outro.png", 320, 320))
        .await
        .assert_redirect();
    let segunda = caminho_da_foto(loja, produto).await?.expect("foto trocada");
    assert_ne!(primeira, segunda);
    disco.assert_missing(&primeira).await;
    disco.assert_exists(&segunda).await;

    // Arquivo que não é imagem é recusado e a foto atual fica.
    app.post(&format!("/produtos/{produto}/foto"))
        .with_cookies_from(&gerente)
        .attach("foto", Attachment::fake("cardapio.pdf", 10))
        .await
        .assert_invalid(&["foto"]);
    assert_eq!(caminho_da_foto(loja, produto).await?.as_deref(), Some(segunda.as_str()));

    app.delete(&format!("/produtos/{produto}/foto"))
        .with_cookies_from(&gerente)
        .await
        .assert_redirect();
    assert_eq!(caminho_da_foto(loja, produto).await?, None);
    disco.assert_missing(&segunda).await;
    assert!(no_cardapio(&app, &public_id, produto).await["foto_url"].is_null());
    Ok(())
}

#[laravel::test]
async fn sem_permissao_de_editar_produto_nao_mexe_na_foto(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let disco = storage::fake("public")?;
    let (loja, _, (produto, _, _)) = ze().await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;

    app.post(&format!("/produtos/{produto}/foto"))
        .with_cookies_from(&vendedor)
        .attach("foto", Attachment::fake_image("lanche.png", 64, 64))
        .await
        .assert_forbidden();
    app.delete(&format!("/produtos/{produto}/foto"))
        .with_cookies_from(&vendedor)
        .await
        .assert_forbidden();
    assert_eq!(caminho_da_foto(loja, produto).await?, None);
    disco.assert_missing(&format!("produtos/{loja}")).await;

    // Produto de outra loja não existe para o gerente do Zé.
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    let da_outra = na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM lojas WHERE nome = 'Hamburgueria Centro'")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("loja");
    let produto_da_outra = em_loja(da_outra, async |tx| {
        db::query!(
            tx,
            "INSERT INTO produtos (tenant_id, categoria_id, nome, preco_centavos, created_at, updated_at)
             SELECT {da_outra}, id, 'Lanche da outra', 1000, now(), now() FROM categorias LIMIT 1
             RETURNING id"
        )
        .scalar::<i64>()
        .await
    })
    .await?;
    if let Some(produto_da_outra) = produto_da_outra {
        app.post(&format!("/produtos/{produto_da_outra}/foto"))
            .with_cookies_from(&gerente)
            .attach("foto", Attachment::fake_image("lanche.png", 64, 64))
            .await
            .assert_not_found();
    }
    Ok(())
}

// Logo e banner da loja: quem configura a loja envia; o cardápio abre com eles; remover apaga o arquivo.
#[laravel::test]
async fn logo_e_banner_da_loja_vao_para_o_cardapio(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let disco = storage::fake("public")?;
    let (loja, public_id, _) = ze().await?;
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;

    for imagem in ["logo", "banner"] {
        app.post(&format!("/configuracoes/imagens/{imagem}"))
            .with_cookies_from(&dono)
            .attach("imagem", Attachment::fake_image("loja.png", 400, 200))
            .await
            .assert_redirect();
    }
    let pagina = app.get(&format!("/cardapio/{public_id}")).await.assert_inertia();
    let logo = pagina
        .prop("imagens.logo")
        .and_then(|v| v.as_str())
        .expect("logo")
        .to_string();
    let banner = pagina
        .prop("imagens.banner")
        .and_then(|v| v.as_str())
        .expect("banner")
        .to_string();
    for url in [&logo, &banner] {
        let caminho = url.strip_prefix("/storage/").expect("no disco público");
        assert!(caminho.starts_with(&format!("lojas/{loja}/")), "{caminho}");
        disco.assert_exists(caminho).await;
    }

    app.post("/configuracoes/imagens/capa")
        .with_cookies_from(&dono)
        .attach("imagem", Attachment::fake_image("loja.png", 40, 40))
        .await
        .assert_not_found();
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    app.delete("/configuracoes/imagens/logo")
        .with_cookies_from(&vendedor)
        .await
        .assert_forbidden();

    app.delete("/configuracoes/imagens/logo")
        .with_cookies_from(&dono)
        .await
        .assert_redirect();
    disco.assert_missing(logo.strip_prefix("/storage/").unwrap()).await;
    app.get(&format!("/cardapio/{public_id}"))
        .await
        .assert_inertia()
        .equals("imagens.logo", serde_json::Value::Null)
        .equals("imagens.banner", banner.as_str());
    Ok(())
}

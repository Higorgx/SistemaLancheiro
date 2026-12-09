// H70 a H73: mesas, garçom, comanda por pessoa e divisão da conta (RF-16).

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

/// Lancheria do Zé com o módulo mesa ligado ou desligado.
async fn modulo_mesa(mesa: bool) -> laravel::Result<i64> {
    let ze = na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM lojas WHERE nome = 'Lancheria do Zé'")
            .scalar::<i64>()
            .await
    })
    .await?
    .unwrap();
    em_loja(ze, async |tx| {
        db::query!(
            tx,
            "UPDATE configuracoes_loja SET modulos = modulos || jsonb_build_object('mesa', {mesa})"
        )
        .update()
        .await
    })
    .await?;
    Ok(ze)
}

async fn cadastrar(app: &Application, sessao: &TestResponse, nome: &str) -> TestResponse {
    app.post("/mesas")
        .with_cookies_from(sessao)
        .header("referer", "/mesas")
        .json(&json!({ "nome": nome }))
        .await
}

fn mesa_do_mapa(mesas: &Value, nome: &str) -> Value {
    mesas
        .as_array()
        .unwrap()
        .iter()
        .find(|mesa| mesa["nome"] == nome)
        .cloned()
        .unwrap()
}

// H70 CA1: com o módulo ligado, a loja cadastra mesas e o mapa mostra livre ou ocupada.
#[laravel::test]
async fn loja_cadastra_mesas_e_o_mapa_mostra_livre_ou_ocupada(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    modulo_mesa(true).await?;
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    cadastrar(&app, &gerente, "1").await.assert_redirect();
    cadastrar(&app, &gerente, "2").await.assert_redirect();
    cadastrar(&app, &gerente, " 2 ").await.assert_invalid(&["nome"]);
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    cadastrar(&app, &vendedor, "3").await.assert_forbidden();

    let mapa = app.get("/mesas").with_cookies_from(&vendedor).await;
    let pagina = mapa.assert_inertia();
    pagina.component("Mesas/Index").has_count("mesas", 2);
    let pagina = pagina.prop("mesas").cloned().unwrap();
    let um = mesa_do_mapa(&pagina, "1");
    assert_eq!(um["ocupada"], false);

    app.post(&format!("/mesas/{}/abertura", um["id"]))
        .with_cookies_from(&vendedor)
        .header("referer", "/mesas")
        .await
        .assert_redirect();
    let pagina = app
        .get("/mesas")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .prop("mesas")
        .cloned()
        .unwrap();
    assert_eq!(mesa_do_mapa(&pagina, "1")["ocupada"], true);
    assert_eq!(mesa_do_mapa(&pagina, "2")["ocupada"], false);
    Ok(())
}

// H70 CA2: mesa ocupada não abre de novo; módulo desligado recusa as rotas.
#[laravel::test]
async fn mesa_ocupada_nao_abre_de_novo_e_modulo_desligado_recusa(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = modulo_mesa(true).await?;
    let mesa = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "INSERT INTO mesas (tenant_id, nome, created_at, updated_at) VALUES ({ze}, '7', now(), now()) RETURNING id"
        )
        .scalar::<i64>()
        .await
    })
    .await?
    .unwrap();
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let abrir = async || {
        app.post(&format!("/mesas/{mesa}/abertura"))
            .with_cookies_from(&vendedor)
            .header("referer", "/mesas")
            .await
    };
    abrir().await.assert_redirect();
    abrir().await.assert_invalid(&["mesa"]);
    let abertas = em_loja(ze, async |tx| {
        db::query!(tx, "SELECT count(*) FROM comandas WHERE fechada_em IS NULL")
            .scalar::<i64>()
            .await
    })
    .await?;
    assert_eq!(abertas, Some(1));

    modulo_mesa(false).await?;
    app.get("/mesas").with_cookies_from(&vendedor).await.assert_not_found();
    abrir().await.assert_not_found();
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    cadastrar(&app, &gerente, "8").await.assert_not_found();
    Ok(())
}

//! Abertura da loja automática ou manual, à vista no topo (H180, D-109).

use app::seeders::SENHA_DEMONSTRACAO;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

async fn entrar(app: &Application, email: &str) -> TestResponse {
    app.post("/login")
        .form([("email", email), ("password", SENHA_DEMONSTRACAO)])
        .await
}

async fn situacao(app: &Application, sessao: &TestResponse) -> serde_json::Value {
    let resposta = app.get("/configuracoes").with_cookies_from(sessao).await;
    resposta.assert_ok();
    resposta
        .assert_inertia()
        .prop("auth.funcionamento")
        .cloned()
        .unwrap_or_default()
}

// H180 CA1, CA2 e CA5: no modo manual, o botão abre e fecha; a pausa vale sobre o botão; no
// automático, o botão é recusado com o motivo.
#[laravel::test]
async fn modo_manual_abre_e_fecha_pelo_botao(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;

    let inicio = situacao(&app, &dono).await;
    assert_eq!(
        (inicio["modo"].as_str(), inicio["aberto"].as_bool()),
        (Some("automatica"), Some(true))
    );
    app.post("/abertura")
        .with_cookies_from(&gerente)
        .header("referer", "/")
        .await
        .assert_invalid(&["abertura"]);

    app.put("/configuracoes/abertura")
        .with_cookies_from(&gerente)
        .form([("modo", "manual")])
        .await
        .assert_forbidden();
    app.put("/configuracoes/abertura")
        .with_cookies_from(&dono)
        .header("referer", "/configuracoes")
        .form([("modo", "manual")])
        .await
        .assert_redirect_to("/configuracoes");
    let fechada = situacao(&app, &dono).await;
    assert_eq!(
        (fechada["aberto"].as_bool(), fechada["texto"].as_str()),
        (Some(false), Some("Fechado"))
    );

    app.post("/abertura")
        .with_cookies_from(&vendedor)
        .await
        .assert_forbidden();
    app.post("/abertura")
        .with_cookies_from(&gerente)
        .header("referer", "/")
        .await
        .assert_redirect_to("/");
    assert_eq!(situacao(&app, &dono).await["aberto"], true);

    app.post("/cardapio-digital/pausa")
        .with_cookies_from(&gerente)
        .header("referer", "/")
        .await
        .assert_redirect_to("/");
    let pausada = situacao(&app, &dono).await;
    assert_eq!(
        (pausada["aberto"].as_bool(), pausada["pausado"].as_bool()),
        (Some(false), Some(true))
    );
    app.delete("/cardapio-digital/pausa")
        .with_cookies_from(&gerente)
        .header("referer", "/")
        .await
        .assert_redirect_to("/");

    app.delete("/abertura")
        .with_cookies_from(&gerente)
        .header("referer", "/")
        .await
        .assert_redirect_to("/");
    assert_eq!(situacao(&app, &dono).await["aberto"], false);

    app.get("/configuracoes")
        .with_cookies_from(&dono)
        .await
        .assert_inertia()
        .equals("abertura", "manual")
        .has_count("horarios", 0);
    Ok(())
}

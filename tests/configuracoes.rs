// H17: o Proprietário altera a configuração da loja e reaplica um modelo sem duplicar nada (RF-01 CA3).

mod comum;

use app::models::{ConfiguracaoLoja, Modelo, Modulos};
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
    .expect("loja do Zé"))
}

async fn configuracao(loja: i64) -> laravel::Result<ConfiguracaoLoja> {
    Ok(em_loja(loja, async |_| ConfiguracaoLoja::query().first().await)
        .await?
        .expect("configuração"))
}

/// Contagem das linhas da loja que um modelo poderia duplicar.
async fn linhas(loja: i64) -> laravel::Result<(Option<i64>, Option<i64>, Option<i64>)> {
    em_loja(loja, async |tx| {
        let perfis = db::query!(tx, "SELECT count(*) FROM perfis").scalar::<i64>().await?;
        let vinculos = db::query!(tx, "SELECT count(*) FROM vinculos_loja_usuario")
            .scalar::<i64>()
            .await?;
        let configs = db::query!(tx, "SELECT count(*) FROM configuracoes_loja")
            .scalar::<i64>()
            .await?;
        Ok((perfis, vinculos, configs))
    })
    .await
}

fn alteracao(modulos: Modulos) -> serde_json::Value {
    json!({ "nome": "Lancheria do Zé Grill", "telefone": "(11) 98888-7777", "modulos": modulos })
}

// CA1: o Proprietário altera nome, telefone e módulos.
#[laravel::test]
async fn proprietario_altera_nome_telefone_e_modulos(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = loja_do_ze().await?;
    let ze = entrar(&app, "proprietario@lancheriadoze.test").await;

    app.get("/configuracoes")
        .with_cookies_from(&ze)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Configuracoes/Edit")
        .equals("nome", "Lancheria do Zé")
        .equals("modelo", "hamburgueria_completa");

    let modulos = Modulos {
        pix: true,
        ..Modulos::default()
    };
    app.put("/configuracoes")
        .with_cookies_from(&ze)
        .json(&alteracao(modulos))
        .await
        .assert_redirect_to("/configuracoes");

    let salva = configuracao(loja).await?;
    assert_eq!(salva.telefone.as_deref(), Some("(11) 98888-7777"));
    assert_eq!(salva.modulos, modulos);
    let nome = na_plataforma(async |tx| {
        db::query!(tx, "SELECT nome FROM lojas WHERE id = {loja}")
            .scalar::<String>()
            .await
    })
    .await?;
    assert_eq!(nome.as_deref(), Some("Lancheria do Zé Grill"));

    app.put("/configuracoes")
        .with_cookies_from(&ze)
        .json(&json!({ "nome": "", "telefone": "1".repeat(21), "modulos": modulos }))
        .await
        .assert_invalid(&["nome", "telefone"]);

    Ok(())
}

// CA2: reaplicar um modelo muda a configuração sem duplicar perfis, vínculos ou configuração.
#[laravel::test]
async fn reaplicar_modelo_nao_duplica_nada(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = loja_do_ze().await?;
    let ze = entrar(&app, "proprietario@lancheriadoze.test").await;
    let antes = linhas(loja).await?;

    for _ in 0..2 {
        app.post("/configuracoes/modelo")
            .with_cookies_from(&ze)
            .json(&json!({ "modelo": "so_delivery" }))
            .await
            .assert_redirect_to("/configuracoes");
    }

    let salva = configuracao(loja).await?;
    assert_eq!(salva.modelo, Modelo::SoDelivery);
    assert_eq!(salva.modulos, Modelo::SoDelivery.modulos());
    assert_eq!(linhas(loja).await?, antes);

    // A outra loja não muda.
    let centro = na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM lojas WHERE nome = 'Hamburgueria Centro'")
            .scalar::<i64>()
            .await
    })
    .await?
    .unwrap();
    assert_eq!(configuracao(centro).await?.modelo, Modelo::HamburgueriaCompleta);

    Ok(())
}

// CA3: gerente, vendedor e contador recebem 403 (RN-14).
#[laravel::test]
async fn so_o_proprietario_mexe_na_configuracao(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = loja_do_ze().await?;

    let contador = entrar(&app, "contador@lancheiro.test").await;
    let contador = app
        .post("/lojas/ativa")
        .with_cookies_from(&contador)
        .form([("loja_id", loja.to_string())])
        .await;
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;

    for sessao in [&gerente, &vendedor, &contador] {
        app.get("/configuracoes")
            .with_cookies_from(sessao)
            .await
            .assert_forbidden();
        app.put("/configuracoes")
            .with_cookies_from(sessao)
            .json(&alteracao(Modulos::default()))
            .await
            .assert_forbidden();
        app.post("/configuracoes/modelo")
            .with_cookies_from(sessao)
            .json(&json!({ "modelo": "so_delivery" }))
            .await
            .assert_forbidden();
    }
    assert_eq!(configuracao(loja).await?.modelo, Modelo::HamburgueriaCompleta);

    // Corpo inválido também recebe 403: a permissão vem antes da validação.
    app.put("/configuracoes")
        .with_cookies_from(&gerente)
        .json(&json!({ "nome": "", "modulos": Modulos::default() }))
        .await
        .assert_forbidden();
    app.post("/configuracoes/modelo")
        .with_cookies_from(&vendedor)
        .json(&json!({ "modelo": "nao_existe" }))
        .await
        .assert_forbidden();

    Ok(())
}

// Loja sem configuração: as três rotas respondem 404 em vez de fingir que salvaram.
#[laravel::test]
async fn loja_sem_configuracao_responde_404(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = loja_do_ze().await?;
    em_loja(loja, async |tx| {
        db::query!(tx, "DELETE FROM configuracoes_loja").delete().await
    })
    .await?;
    let ze = entrar(&app, "proprietario@lancheriadoze.test").await;

    app.get("/configuracoes")
        .with_cookies_from(&ze)
        .await
        .assert_not_found();
    app.put("/configuracoes")
        .with_cookies_from(&ze)
        .json(&alteracao(Modulos::default()))
        .await
        .assert_not_found();
    app.post("/configuracoes/modelo")
        .with_cookies_from(&ze)
        .json(&json!({ "modelo": "so_delivery" }))
        .await
        .assert_not_found();

    Ok(())
}

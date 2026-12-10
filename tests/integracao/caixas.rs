// H36: abrir caixa (RF-09 CA1 e erro de segunda abertura, UC-02).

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
    Ok(na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM lojas WHERE nome = {nome}")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("loja"))
}

async fn usuario(email: &str) -> laravel::Result<i64> {
    let email = email.to_string();
    Ok(na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM users WHERE email = {email}")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("usuário"))
}

/// (usuário, aparelho, valor inicial, segundos desde a abertura) dos caixas abertos da loja.
async fn caixas(loja: i64) -> laravel::Result<Vec<(i64, String, i64, i64)>> {
    em_loja(loja, async |tx| {
        let linhas = db::query!(
            tx,
            "SELECT usuario_id, aparelho, valor_inicial_centavos,
                    extract(epoch FROM now() - aberto_em)::bigint AS desde
             FROM caixas WHERE fechado_em IS NULL ORDER BY id"
        )
        .select()
        .await?;
        linhas
            .iter()
            .map(|linha| {
                Ok((
                    linha.try_get("usuario_id")?,
                    linha.try_get("aparelho")?,
                    linha.try_get("valor_inicial_centavos")?,
                    linha.try_get("desde")?,
                ))
            })
            .collect()
    })
    .await
}

async fn abrir(app: &Application, sessao: &TestResponse, aparelho: &str, valor: i64) -> TestResponse {
    app.post("/caixas")
        .with_cookies_from(sessao)
        .json(&json!({ "aparelho": aparelho, "valor_inicial_centavos": valor }))
        .await
}

// CA1: a abertura registra usuário, aparelho, data/hora e valor inicial; o trilho mostra o caixa.
#[laravel::test]
async fn abrir_caixa_registra_usuario_aparelho_hora_e_valor(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let bruno = usuario("vendedor@lancheriadoze.test").await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;

    // Sem caixa, o trilho não mostra caixa.
    app.get("/caixa")
        .with_cookies_from(&vendedor)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Caixa/Index")
        .has_count("caixas", 0)
        .equals("auth.caixa", Value::Null);

    // Valor negativo e aparelho sem identificação não abrem.
    abrir(&app, &vendedor, "A1B2", -1)
        .await
        .assert_invalid(&["valor_inicial_centavos"]);
    abrir(&app, &vendedor, "", 10000).await.assert_invalid(&["aparelho"]);
    assert!(caixas(ze).await?.is_empty());

    abrir(&app, &vendedor, "A1B2", 15050).await.assert_redirect_to("/caixa");
    let abertos = caixas(ze).await?;
    assert_eq!(abertos.len(), 1);
    let (dono, aparelho, valor, desde) = &abertos[0];
    assert_eq!((*dono, aparelho.as_str(), *valor), (bruno, "A1B2", 15050));
    assert!((0..60).contains(desde), "aberto há {desde} s");

    app.get("/caixa")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .has_count("caixas", 1)
        .equals("caixas.0.aparelho", "A1B2")
        .equals("caixas.0.operador", "Bruno Lima")
        .equals("caixas.0.valor_inicial_centavos", 15050)
        .equals("auth.caixa", "caixa A1B2");

    Ok(())
}

// CA2: caixa já aberto no aparelho recusa segunda abertura; outro aparelho abre o seu.
#[laravel::test]
async fn caixa_aberto_no_aparelho_recusa_segunda_abertura(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;

    abrir(&app, &vendedor, "A1B2", 10000).await.assert_redirect_to("/caixa");
    abrir(&app, &vendedor, "A1B2", 20000)
        .await
        .assert_invalid(&["aparelho"]);
    abrir(&app, &gerente, "A1B2", 5000).await.assert_invalid(&["aparelho"]);
    abrir(&app, &gerente, "C3D4", 5000).await.assert_redirect_to("/caixa");

    let abertos: Vec<(String, i64)> = caixas(ze)
        .await?
        .into_iter()
        .map(|(_, aparelho, valor, _)| (aparelho, valor))
        .collect();
    assert_eq!(abertos, [("A1B2".to_string(), 10000), ("C3D4".to_string(), 5000)]);

    // O mesmo nome de aparelho em outra loja não esbarra no caixa desta.
    let centro = loja("Hamburgueria Centro").await?;
    let gerente_centro = entrar(&app, "gerente@hamburgueriacentro.test").await;
    abrir(&app, &gerente_centro, "A1B2", 0)
        .await
        .assert_redirect_to("/caixa");
    assert_eq!(caixas(centro).await?.len(), 1);
    assert_eq!(caixas(ze).await?.len(), 2);

    // H115: aberto do PDV, volta para o PDV.
    app.post("/caixas")
        .with_cookies_from(&vendedor)
        .json(&json!({ "aparelho": "E5F6", "valor_inicial_centavos": 0, "do_pdv": true }))
        .await
        .assert_redirect_to("/pdv");
    assert_eq!(caixas(ze).await?.len(), 3);

    Ok(())
}

// CA3: a abertura exige conexão: só a rota do servidor abre caixa. O aparelho sem internet não tem
// como abrir pela fila de eventos, e quem não opera caixa não abre.
#[laravel::test]
async fn abertura_so_pela_rota_do_servidor(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;

    let resposta = app
        .post("/sync/eventos")
        .with_cookies_from(&vendedor)
        .json(&json!({ "eventos": [{
            "id": "0195f4a0-0000-7000-8000-0000000000e1",
            "loja": ze,
            "tipo": "caixa_aberto",
            "aparelho": "A1B2",
            "sequencia": 1,
            "criado_em": "2026-12-08T08:00:00-03:00",
            "dados": { "valor_inicial_centavos": 10000 },
        }] }))
        .await;
    resposta.assert_ok();
    assert_eq!(resposta.json()[0]["estado"], "rejeitado");
    assert!(caixas(ze).await?.is_empty());

    let contador = entrar(&app, "contador@lancheiro.test").await;
    let contador = app
        .post("/lojas/ativa")
        .with_cookies_from(&contador)
        .form([("loja_id", ze.to_string())])
        .await;
    abrir(&app, &contador, "E5F6", 0).await.assert_forbidden();
    app.get("/caixa").with_cookies_from(&contador).await.assert_forbidden();
    assert!(caixas(ze).await?.is_empty());

    Ok(())
}

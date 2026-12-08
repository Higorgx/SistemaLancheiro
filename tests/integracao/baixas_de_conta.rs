// H85: baixa parcial e cancelamento com histórico (RF-20 CA2, CA3 e erro). A regra da baixa tem
// teste de unidade em src/financeiro.rs; aqui, o caminho pela tela, os perfis e a outra loja (D-91).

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

async fn postar(app: &Application, sessao: &TestResponse, url: &str, dados: Value) -> TestResponse {
    app.post(url)
        .with_cookies_from(sessao)
        .header("referer", "/contas")
        .json(&dados)
        .await
}

/// Lança uma conta a pagar de R$ 100,00 e devolve o id.
async fn lancar(app: &Application, sessao: &TestResponse, loja: i64, origem: &str) -> laravel::Result<i64> {
    postar(
        app,
        sessao,
        "/contas",
        json!({ "tipo": "pagar", "origem": origem, "valor_centavos": 10000, "vencimento": "2026-12-20", "parcelas": 1 }),
    )
    .await
    .assert_redirect_to("/contas");
    let origem = origem.to_string();
    Ok(em_loja(loja, async move |tx| {
        db::query!(tx, "SELECT id FROM contas WHERE origem = {origem}")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("conta"))
}

async fn conta(loja: i64, id: i64) -> laravel::Result<(String, i64, Option<String>)> {
    Ok(em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT status, pago_centavos, motivo_do_cancelamento FROM contas WHERE id = {id}"
        )
        .select_as::<(String, i64, Option<String>)>()
        .await
    })
    .await?
    .remove(0))
}

async fn baixas(loja: i64, id: i64) -> laravel::Result<Vec<(i64, i64, String)>> {
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT valor_centavos, saldo_restante_centavos, pago_em::text FROM baixas_de_conta
             WHERE conta_id = {id} ORDER BY id"
        )
        .select_as::<(i64, i64, String)>()
        .await
    })
    .await
}

// CA1 e CA2: baixa parcial registra o valor e o saldo; baixa acima do saldo é recusada sem efeito; a
// baixa do saldo quita, e conta quitada não recebe outra baixa nem é cancelada.
#[laravel::test]
async fn baixa_parcial_registra_saldo_e_baixa_acima_do_saldo_e_recusada(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    let id = lancar(&app, &dono, ze, "Boleto do açougue").await?;
    let url = format!("/contas/{id}/baixas");

    postar(
        &app,
        &gerente,
        &url,
        json!({ "valor_centavos": 4000, "pago_em": "2026-12-08" }),
    )
    .await
    .assert_redirect_to("/contas");
    assert_eq!(conta(ze, id).await?, ("parcial".into(), 4000, None));
    assert_eq!(baixas(ze, id).await?, [(4000, 6000, "2026-12-08".into())]);

    // CA2: R$ 60,01 passa do saldo de R$ 60,00.
    postar(
        &app,
        &dono,
        &url,
        json!({ "valor_centavos": 6001, "pago_em": "2026-12-09" }),
    )
    .await
    .assert_invalid(&["valor_centavos"]);
    assert_eq!(conta(ze, id).await?, ("parcial".into(), 4000, None));
    assert_eq!(baixas(ze, id).await?.len(), 1);
    for dados in [
        json!({ "valor_centavos": 0, "pago_em": "2026-12-09" }),
        json!({ "valor_centavos": -100, "pago_em": "2026-12-09" }),
    ] {
        postar(&app, &dono, &url, dados)
            .await
            .assert_invalid(&["valor_centavos"]);
    }
    postar(
        &app,
        &dono,
        &url,
        json!({ "valor_centavos": 100, "pago_em": "2026-13-01" }),
    )
    .await
    .assert_invalid(&["pago_em"]);

    postar(
        &app,
        &dono,
        &url,
        json!({ "valor_centavos": 6000, "pago_em": "2026-12-10" }),
    )
    .await
    .assert_redirect_to("/contas");
    assert_eq!(conta(ze, id).await?, ("quitada".into(), 10000, None));
    assert_eq!(
        baixas(ze, id).await?,
        [(4000, 6000, "2026-12-08".into()), (6000, 0, "2026-12-10".into())]
    );
    postar(
        &app,
        &dono,
        &url,
        json!({ "valor_centavos": 1, "pago_em": "2026-12-10" }),
    )
    .await
    .assert_invalid(&["valor_centavos"]);
    postar(
        &app,
        &dono,
        &format!("/contas/{id}/cancelamento"),
        json!({ "motivo": "Engano" }),
    )
    .await
    .assert_invalid(&["motivo"]);
    assert_eq!(conta(ze, id).await?.0, "quitada");

    // A tela mostra o histórico de baixas com o saldo de cada uma.
    app.get("/contas")
        .with_cookies_from(&dono)
        .await
        .assert_inertia()
        .equals("contas.0.pago_centavos", 10000)
        .has_count("contas.0.baixas", 2)
        .equals("contas.0.baixas.0.saldo_restante_centavos", 6000)
        .equals("contas.0.baixas.1.pago_em", "2026-12-10");
    Ok(())
}

// CA3: cancelar muda o status e guarda o motivo; as baixas feitas antes continuam. Conta cancelada não
// recebe baixa nem novo cancelamento; sem motivo, o cancelamento é recusado.
#[laravel::test]
async fn cancelamento_muda_o_status_e_mantem_o_historico(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    let id = lancar(&app, &dono, ze, "Conserto da chapa").await?;
    let cancelar = format!("/contas/{id}/cancelamento");

    postar(
        &app,
        &dono,
        &format!("/contas/{id}/baixas"),
        json!({ "valor_centavos": 2500, "pago_em": "2026-12-08" }),
    )
    .await
    .assert_redirect_to("/contas");
    postar(&app, &dono, &cancelar, json!({ "motivo": " " }))
        .await
        .assert_invalid(&["motivo"]);
    postar(
        &app,
        &dono,
        &cancelar,
        json!({ "motivo": "Técnico não veio; acerto do sinal à parte." }),
    )
    .await
    .assert_redirect_to("/contas");

    assert_eq!(
        conta(ze, id).await?,
        (
            "cancelada".into(),
            2500,
            Some("Técnico não veio; acerto do sinal à parte.".into())
        )
    );
    assert_eq!(baixas(ze, id).await?, [(2500, 7500, "2026-12-08".into())]);
    let quem = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "SELECT u.email FROM contas c JOIN users u ON u.id = c.cancelada_por WHERE c.id = {id} AND c.cancelada_em IS NOT NULL"
        )
        .scalar::<String>()
        .await
    })
    .await?;
    assert_eq!(quem.as_deref(), Some("proprietario@lancheriadoze.test"));

    postar(
        &app,
        &dono,
        &format!("/contas/{id}/baixas"),
        json!({ "valor_centavos": 100, "pago_em": "2026-12-09" }),
    )
    .await
    .assert_invalid(&["valor_centavos"]);
    postar(&app, &dono, &cancelar, json!({ "motivo": "De novo" }))
        .await
        .assert_invalid(&["motivo"]);
    assert_eq!(baixas(ze, id).await?.len(), 1);

    app.get("/contas")
        .with_cookies_from(&dono)
        .await
        .assert_inertia()
        .equals("contas.0.status", "cancelada")
        .equals(
            "contas.0.motivo_do_cancelamento",
            "Técnico não veio; acerto do sinal à parte.",
        )
        .has_count("contas.0.baixas", 1);
    Ok(())
}

// Vendedor e contador não dão baixa nem cancelam; a outra loja não alcança a conta.
#[laravel::test]
async fn so_quem_lanca_da_baixa_e_cancela_na_propria_loja(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    let id = lancar(&app, &dono, ze, "Gás").await?;
    let baixa = json!({ "valor_centavos": 1000, "pago_em": "2026-12-08" });
    let motivo = json!({ "motivo": "Teste de acesso" });

    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let contador = entrar(&app, "contador@lancheiro.test").await;
    let contador = app
        .post("/lojas/ativa")
        .with_cookies_from(&contador)
        .form([("loja_id", ze.to_string())])
        .await;
    for sessao in [&vendedor, &contador] {
        postar(&app, sessao, &format!("/contas/{id}/baixas"), baixa.clone())
            .await
            .assert_forbidden();
        postar(&app, sessao, &format!("/contas/{id}/cancelamento"), motivo.clone())
            .await
            .assert_forbidden();
    }
    let centro = entrar(&app, "proprietario@hamburgueriacentro.test").await;
    postar(&app, &centro, &format!("/contas/{id}/baixas"), baixa)
        .await
        .assert_not_found();
    postar(&app, &centro, &format!("/contas/{id}/cancelamento"), motivo)
        .await
        .assert_not_found();
    assert_eq!(conta(ze, id).await?, ("aberta".into(), 0, None));
    assert!(baixas(ze, id).await?.is_empty());
    Ok(())
}

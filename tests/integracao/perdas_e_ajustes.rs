// H56: perdas e ajustes (RF-13 CA2, CA3). Perda registra motivo, quantidade e usuário; ajuste
// registra saldo anterior, saldo novo e usuário (D-50).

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

async fn lancar(app: &Application, sessao: &TestResponse, url: &str, dados: Value) -> TestResponse {
    app.post(url)
        .with_cookies_from(sessao)
        .header("referer", "/insumos")
        .json(&dados)
        .await
}

/// Carne com 2 kg de saldo.
async fn carne(loja: i64) -> laravel::Result<i64> {
    Ok(em_loja(loja, async |tx| {
        db::query!(
            tx,
            "INSERT INTO insumos (tenant_id, nome, unidade, saldo, created_at, updated_at)
             VALUES ({loja}, 'Carne', 'kg', 2, now(), now()) RETURNING id"
        )
        .scalar::<i64>()
        .await
    })
    .await?
    .expect("insumo"))
}

async fn saldo(loja: i64, insumo: i64) -> laravel::Result<String> {
    Ok(em_loja(loja, async |tx| {
        db::query!(tx, "SELECT saldo::text FROM insumos WHERE id = {insumo}")
            .scalar::<String>()
            .await
    })
    .await?
    .expect("saldo"))
}

/// (tipo, quantidade, saldo anterior, motivo, e-mail de quem fez), do mais antigo ao mais novo.
async fn movimentos(loja: i64, insumo: i64) -> laravel::Result<Vec<(String, String, String, String, String)>> {
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT m.tipo, m.quantidade::text, m.saldo_anterior::text, m.motivo, u.email
             FROM movimentos_de_estoque m JOIN users u ON u.id = m.usuario_id
             WHERE m.insumo_id = {insumo} ORDER BY m.id"
        )
        .select_as::<(String, String, String, String, String)>()
        .await
    })
    .await
}

fn linha(
    tipo: &str,
    quantidade: &str,
    anterior: &str,
    motivo: &str,
    email: &str,
) -> (String, String, String, String, String) {
    (
        tipo.into(),
        quantidade.into(),
        anterior.into(),
        motivo.into(),
        email.into(),
    )
}

// CA1: perda registra motivo, quantidade e usuário; não passa do saldo.
#[laravel::test]
async fn perda_registra_motivo_quantidade_e_usuario(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let carne = carne(ze).await?;
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    let perdas = format!("/insumos/{carne}/perdas");

    lancar(
        &app,
        &gerente,
        &perdas,
        json!({ "quantidade": "0,350", "motivo": " Venceu na geladeira " }),
    )
    .await
    .assert_redirect_to(&format!("/insumos/{carne}"));
    assert_eq!(saldo(ze, carne).await?, "1.650");
    assert_eq!(
        movimentos(ze, carne).await?,
        [linha(
            "perda",
            "-0.350",
            "2.000",
            "Venceu na geladeira",
            "gerente@lancheriadoze.test"
        )]
    );

    for (dados, campo, mensagem) in [
        (
            json!({ "quantidade": "0", "motivo": "x" }),
            "quantidade",
            "A quantidade perdida precisa ser maior que zero.",
        ),
        (
            json!({ "quantidade": "2", "motivo": "x" }),
            "quantidade",
            "A perda passa do saldo de 1,65 kg. Ajuste o saldo antes.",
        ),
        (
            json!({ "quantidade": "abc", "motivo": "x" }),
            "quantidade",
            "Quantidade inválida: use números, como 2 ou 0,150.",
        ),
        (
            json!({ "quantidade": "1", "motivo": "  " }),
            "motivo",
            "Informe o motivo da perda.",
        ),
    ] {
        lancar(&app, &gerente, &perdas, dados)
            .await
            .assert_invalid_messages(&[(campo, mensagem)]);
    }
    assert_eq!(saldo(ze, carne).await?, "1.650");

    app.get(&format!("/insumos/{carne}"))
        .with_cookies_from(&gerente)
        .await
        .assert_inertia()
        .component("Insumos/Show")
        .equals("insumo.saldo_milesimos", 1650)
        .has_count("movimentos", 1)
        .equals("movimentos.0.tipo", "perda")
        .equals("movimentos.0.quantidade_milesimos", -350)
        .equals("movimentos.0.saldo_anterior_milesimos", 2000)
        .equals("movimentos.0.motivo", "Venceu na geladeira")
        .equals("movimentos.0.usuario", "Ana Souza")
        .equals("pode_editar", true);

    // O banco recusa perda sem motivo ou com quantidade positiva.
    for (quantidade, motivo) in [(-1_i64, None), (1, Some("Sobrou"))] {
        let erro = em_loja(ze, async |tx| {
            db::query!(
                tx,
                "INSERT INTO movimentos_de_estoque (tenant_id, insumo_id, tipo, quantidade, saldo_anterior, motivo,
                                                    usuario_id, created_at, updated_at)
                 VALUES ({ze}, {carne}, 'perda', {quantidade}, 0, {motivo}, (SELECT min(id) FROM users), now(), now())"
            )
            .insert()
            .await
        })
        .await
        .expect_err("perda inválida");
        assert!(db::is_check_violation(&erro), "{erro:?}");
    }

    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    lancar(&app, &vendedor, &perdas, json!({ "quantidade": "1", "motivo": "x" }))
        .await
        .assert_forbidden();
    let dono_do_centro = entrar(&app, "proprietario@hamburgueriacentro.test").await;
    lancar(
        &app,
        &dono_do_centro,
        &perdas,
        json!({ "quantidade": "1", "motivo": "x" }),
    )
    .await
    .assert_not_found();
    app.get(&format!("/insumos/{carne}"))
        .with_cookies_from(&dono_do_centro)
        .await
        .assert_not_found();
    assert_eq!(saldo(ze, carne).await?, "1.650");
    Ok(())
}

// CA2: ajuste registra saldo anterior, saldo novo e usuário.
#[laravel::test]
async fn ajuste_registra_saldo_anterior_novo_e_usuario(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let carne = carne(ze).await?;
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    let ajustes = format!("/insumos/{carne}/ajustes");

    lancar(
        &app,
        &dono,
        &ajustes,
        json!({ "saldo": "2,4", "motivo": "Contagem da manhã" }),
    )
    .await
    .assert_redirect_to(&format!("/insumos/{carne}"));
    lancar(
        &app,
        &dono,
        &ajustes,
        json!({ "saldo": "0", "motivo": "Carne descartada na vistoria" }),
    )
    .await
    .assert_redirect_to(&format!("/insumos/{carne}"));
    assert_eq!(saldo(ze, carne).await?, "0.000");
    assert_eq!(
        movimentos(ze, carne).await?,
        [
            linha(
                "ajuste",
                "0.400",
                "2.000",
                "Contagem da manhã",
                "proprietario@lancheriadoze.test"
            ),
            linha(
                "ajuste",
                "-2.400",
                "2.400",
                "Carne descartada na vistoria",
                "proprietario@lancheriadoze.test"
            ),
        ]
    );
    app.get(&format!("/insumos/{carne}"))
        .with_cookies_from(&dono)
        .await
        .assert_inertia()
        .has_count("movimentos", 2)
        .equals("movimentos.0.tipo", "ajuste")
        .equals("movimentos.0.saldo_anterior_milesimos", 2400)
        .equals("movimentos.0.quantidade_milesimos", -2400)
        .equals("movimentos.0.usuario", "José Almeida");

    for (dados, campo, mensagem) in [
        (json!({ "saldo": "0", "motivo": "x" }), "saldo", "O saldo já é 0 kg."),
        (
            json!({ "saldo": "-1", "motivo": "x" }),
            "saldo",
            "Quantidade inválida: use números, como 2 ou 0,150.",
        ),
        (
            json!({ "saldo": "3", "motivo": "" }),
            "motivo",
            "Informe o motivo do ajuste.",
        ),
    ] {
        lancar(&app, &dono, &ajustes, dados)
            .await
            .assert_invalid_messages(&[(campo, mensagem)]);
    }

    // O contador consulta a página do insumo, mas não ajusta.
    let contador = entrar(&app, "contador@lancheiro.test").await;
    let contador = app
        .post("/lojas/ativa")
        .with_cookies_from(&contador)
        .form([("loja_id", ze.to_string())])
        .await;
    app.get(&format!("/insumos/{carne}"))
        .with_cookies_from(&contador)
        .await
        .assert_inertia()
        .equals("pode_editar", false);
    lancar(&app, &contador, &ajustes, json!({ "saldo": "5", "motivo": "x" }))
        .await
        .assert_forbidden();
    assert_eq!(saldo(ze, carne).await?, "0.000");
    Ok(())
}

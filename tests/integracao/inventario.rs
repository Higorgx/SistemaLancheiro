// H57: inventário (RF-13 CA4). Registra a contagem por insumo, gera a diferença por item e, ao
// concluir, ajusta os saldos (D-51).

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

async fn postar(app: &Application, sessao: &TestResponse, url: &str) -> TestResponse {
    app.post(url)
        .with_cookies_from(sessao)
        .header("referer", "/inventarios")
        .json(&json!({}))
        .await
}

async fn contar(app: &Application, sessao: &TestResponse, inventario: i64, itens: Value) -> TestResponse {
    app.put(&format!("/inventarios/{inventario}"))
        .with_cookies_from(sessao)
        .header("referer", format!("/inventarios/{inventario}"))
        .json(&json!({ "itens": itens }))
        .await
}

async fn saldos(loja: i64) -> laravel::Result<Vec<(String, String)>> {
    em_loja(loja, async |tx| {
        db::query!(tx, "SELECT nome, saldo::text FROM insumos ORDER BY id")
            .select_as::<(String, String)>()
            .await
    })
    .await
}

/// (insumo, item do inventário) em ordem de insumo.
async fn itens(loja: i64, inventario: i64) -> laravel::Result<Vec<(String, i64)>> {
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT s.nome, i.id FROM itens_do_inventario i JOIN insumos s ON s.id = i.insumo_id
             WHERE i.inventario_id = {inventario} ORDER BY s.id"
        )
        .select_as::<(String, i64)>()
        .await
    })
    .await
}

#[laravel::test]
async fn inventario_conta_gera_diferenca_e_ajusta_ao_concluir(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    em_loja(ze, async |tx| {
        db::query!(
            tx,
            "INSERT INTO insumos (tenant_id, nome, unidade, saldo, created_at, updated_at) VALUES
                ({ze}, 'Pão', 'un', 10, now(), now()), ({ze}, 'Carne', 'kg', 2, now(), now()),
                ({ze}, 'Queijo', 'kg', 1, now(), now())"
        )
        .insert()
        .await
    })
    .await?;
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;

    let aberto = postar(&app, &gerente, "/inventarios").await;
    let inventario = em_loja(ze, async |tx| {
        db::query!(tx, "SELECT id FROM inventarios WHERE concluido_em IS NULL")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("inventário");
    aberto.assert_redirect_to(&format!("/inventarios/{inventario}"));
    // Um aberto por loja: abrir de novo leva ao mesmo.
    postar(&app, &gerente, "/inventarios")
        .await
        .assert_redirect_to(&format!("/inventarios/{inventario}"));
    let lista = itens(ze, inventario).await?;
    assert_eq!(
        lista.iter().map(|(nome, _)| nome.as_str()).collect::<Vec<_>>(),
        ["Pão", "Carne", "Queijo"]
    );
    let (pao, carne, queijo) = (lista[0].1, lista[1].1, lista[2].1);

    contar(
        &app,
        &gerente,
        inventario,
        json!([
            { "item_id": pao, "contado": "8" },
            { "item_id": carne, "contado": "2,250" },
            { "item_id": queijo, "contado": "" },
        ]),
    )
    .await
    .assert_redirect_to(&format!("/inventarios/{inventario}"));
    contar(&app, &gerente, inventario, json!([{ "item_id": pao, "contado": "-1" }]))
        .await
        .assert_invalid_messages(&[("itens", "Quantidade inválida: use números, como 2 ou 0,150.")]);
    contar(
        &app,
        &gerente,
        inventario,
        json!([{ "item_id": pao, "contado": "1" }, { "item_id": 999_999, "contado": "1" }]),
    )
    .await
    .assert_invalid_messages(&[("itens", "Item não pertence a este inventário.")]);

    // A contagem não mexe no saldo antes de concluir; a perda lançada no meio entra na diferença.
    assert_eq!(saldos(ze).await?[0], ("Pão".to_string(), "10.000".to_string()));
    let insumo_pao = em_loja(ze, async |tx| {
        db::query!(tx, "SELECT id FROM insumos WHERE nome = 'Pão'")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("pão");
    app.post(&format!("/insumos/{insumo_pao}/perdas"))
        .with_cookies_from(&gerente)
        .json(&json!({ "quantidade": "1", "motivo": "Caiu no chão" }))
        .await
        .assert_redirect_to(&format!("/insumos/{insumo_pao}"));
    app.get(&format!("/inventarios/{inventario}"))
        .with_cookies_from(&gerente)
        .await
        .assert_inertia()
        .component("Inventarios/Show")
        .equals("inventario.contados", 2)
        .equals("inventario.itens", 3)
        .has_count("itens", 3)
        .equals("itens.1.insumo", "Pão")
        .equals("itens.1.saldo_milesimos", 9000)
        .equals("itens.1.contado_milesimos", 8000)
        .equals("itens.1.diferenca_milesimos", Value::Null)
        .equals("itens.2.contado_milesimos", Value::Null);

    postar(&app, &gerente, &format!("/inventarios/{inventario}/conclusao"))
        .await
        .assert_redirect_to(&format!("/inventarios/{inventario}"));
    assert_eq!(
        saldos(ze).await?,
        [("Pão", "8.000"), ("Carne", "2.250"), ("Queijo", "1.000")].map(|(a, b)| (a.to_string(), b.to_string()))
    );
    let diferencas = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "SELECT s.nome, i.saldo_no_sistema::text, i.contado::text, i.diferenca::text
             FROM itens_do_inventario i JOIN insumos s ON s.id = i.insumo_id
             WHERE i.inventario_id = {inventario} ORDER BY s.id"
        )
        .select_as::<(String, Option<String>, Option<String>, Option<String>)>()
        .await
    })
    .await?;
    let texto = |valor: &str| Some(valor.to_string());
    assert_eq!(
        diferencas,
        [
            ("Pão".to_string(), texto("9.000"), texto("8.000"), texto("-1.000")),
            ("Carne".to_string(), texto("2.000"), texto("2.250"), texto("0.250")),
            ("Queijo".to_string(), None, None, None),
        ]
    );
    let movimentos = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "SELECT s.nome, m.quantidade::text, m.saldo_anterior::text FROM movimentos_de_estoque m
             JOIN insumos s ON s.id = m.insumo_id
             WHERE m.tipo = 'inventario' AND m.inventario_id = {inventario} ORDER BY s.id"
        )
        .select_as::<(String, String, String)>()
        .await
    })
    .await?;
    assert_eq!(
        movimentos,
        [("Pão", "-1.000", "9.000"), ("Carne", "0.250", "2.000")].map(|(a, b, c)| (
            a.to_string(),
            b.to_string(),
            c.to_string()
        ))
    );
    app.get(&format!("/inventarios/{inventario}"))
        .with_cookies_from(&gerente)
        .await
        .assert_inertia()
        .equals("inventario.concluido_por", "Ana Souza")
        .equals("itens.1.saldo_milesimos", 9000)
        .equals("itens.1.diferenca_milesimos", -1000)
        .equals("itens.0.diferenca_milesimos", 250);

    // Concluído não muda mais; um novo precisa de contagem para concluir.
    postar(&app, &gerente, &format!("/inventarios/{inventario}/conclusao"))
        .await
        .assert_invalid_messages(&[("inventario", "Este inventário já foi concluído.")]);
    contar(&app, &gerente, inventario, json!([{ "item_id": pao, "contado": "1" }]))
        .await
        .assert_invalid_messages(&[("itens", "Este inventário já foi concluído.")]);
    let reaberto = postar(&app, &gerente, "/inventarios").await;
    let novo = em_loja(ze, async |tx| {
        db::query!(tx, "SELECT id FROM inventarios WHERE concluido_em IS NULL")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("novo");
    assert_ne!(novo, inventario);
    reaberto.assert_redirect_to(&format!("/inventarios/{novo}"));
    postar(&app, &gerente, &format!("/inventarios/{novo}/conclusao"))
        .await
        .assert_invalid_messages(&[("inventario", "Conte pelo menos um insumo antes de concluir.")]);
    app.get("/inventarios")
        .with_cookies_from(&gerente)
        .await
        .assert_inertia()
        .component("Inventarios/Index")
        .has_count("inventarios", 2)
        .equals("inventarios.0.id", novo)
        .equals("inventarios.1.contados", 2);

    // O banco aceita só um inventário aberto por loja.
    let erro = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "INSERT INTO inventarios (tenant_id, usuario_id, created_at, updated_at)
             VALUES ({ze}, (SELECT min(id) FROM users), now(), now())"
        )
        .insert()
        .await
    })
    .await
    .expect_err("segundo aberto");
    assert!(db::is_unique_violation(&erro), "{erro:?}");

    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    app.get("/inventarios")
        .with_cookies_from(&vendedor)
        .await
        .assert_forbidden();
    let contador = entrar(&app, "contador@lancheiro.test").await;
    let contador = app
        .post("/lojas/ativa")
        .with_cookies_from(&contador)
        .form([("loja_id", ze.to_string())])
        .await;
    app.get(&format!("/inventarios/{inventario}"))
        .with_cookies_from(&contador)
        .await
        .assert_inertia()
        .equals("pode_editar", false);
    postar(&app, &contador, &format!("/inventarios/{novo}/conclusao"))
        .await
        .assert_forbidden();
    contar(&app, &contador, novo, json!([{ "item_id": pao, "contado": "1" }]))
        .await
        .assert_forbidden();
    let dono_do_centro = entrar(&app, "proprietario@hamburgueriacentro.test").await;
    app.get(&format!("/inventarios/{inventario}"))
        .with_cookies_from(&dono_do_centro)
        .await
        .assert_not_found();
    postar(&app, &dono_do_centro, &format!("/inventarios/{novo}/conclusao"))
        .await
        .assert_not_found();
    Ok(())
}

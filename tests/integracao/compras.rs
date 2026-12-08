// H54: compra e entrada de mercadoria (RF-12 CA2 a CA4, erro). A compra liga itens a um fornecedor;
// confirmar a entrada soma ao saldo e recalcula o custo médio ponderado; quantidade ou custo menor ou
// igual a zero impede confirmar (D-48).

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

async fn comprar(app: &Application, sessao: &TestResponse, dados: Value) -> TestResponse {
    app.post("/compras")
        .with_cookies_from(sessao)
        .header("referer", "/compras")
        .json(&dados)
        .await
}

async fn criar(loja: i64, sql: &'static str) -> laravel::Result<i64> {
    Ok(em_loja(loja, async move |tx| {
        let id = match sql {
            "fornecedor" => {
                db::query!(
                    tx,
                    "INSERT INTO fornecedores (tenant_id, nome, contato, created_at, updated_at)
                 VALUES ({loja}, 'Açougue do Bairro', 'Seu Antônio', now(), now()) RETURNING id"
                )
                .scalar::<i64>()
                .await?
            }
            "carne" => {
                db::query!(
                    tx,
                    "INSERT INTO insumos (tenant_id, nome, unidade, created_at, updated_at)
                 VALUES ({loja}, 'Carne moída', 'kg', now(), now()) RETURNING id"
                )
                .scalar::<i64>()
                .await?
            }
            _ => {
                db::query!(
                    tx,
                    "INSERT INTO insumos (tenant_id, nome, unidade, created_at, updated_at)
                 VALUES ({loja}, 'Pão', 'un', now(), now()) RETURNING id"
                )
                .scalar::<i64>()
                .await?
            }
        };
        Ok(id)
    })
    .await?
    .expect("id"))
}

/// Saldo e custo médio como o banco guarda: ("15.000", "2200.0000").
async fn estoque(loja: i64, insumo: i64) -> laravel::Result<(String, String)> {
    Ok(em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT saldo::text, custo_medio_centavos::text FROM insumos WHERE id = {insumo}"
        )
        .select_as::<(String, String)>()
        .await
    })
    .await?
    .remove(0))
}

async fn quantas_compras(loja: i64) -> laravel::Result<i64> {
    Ok(em_loja(loja, async |tx| {
        db::query!(tx, "SELECT count(*) FROM compras").scalar::<i64>().await
    })
    .await?
    .unwrap_or_default())
}

// CA1 e CA2: a compra liga os itens ao fornecedor; a entrada soma ao saldo e recalcula o custo médio.
#[laravel::test]
async fn compra_liga_itens_ao_fornecedor_e_recalcula_o_custo_medio(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let (acougue, carne, pao) = (
        criar(ze, "fornecedor").await?,
        criar(ze, "carne").await?,
        criar(ze, "pao").await?,
    );
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;

    comprar(
        &app,
        &gerente,
        json!({ "fornecedor_id": acougue, "itens": [
            { "insumo_id": carne, "quantidade": "10", "custo_unitario_centavos": 2000 },
            { "insumo_id": pao, "quantidade": "40", "custo_unitario_centavos": 75 },
        ] }),
    )
    .await
    .assert_redirect_to("/compras");
    assert_eq!(estoque(ze, carne).await?, ("10.000".into(), "2000.0000".into()));
    assert_eq!(estoque(ze, pao).await?, ("40.000".into(), "75.0000".into()));

    // 10 kg a R$ 20,00 + 5 kg a R$ 26,00: 15 kg a R$ 22,00.
    comprar(
        &app,
        &gerente,
        json!({ "fornecedor_id": acougue, "itens": [
            { "insumo_id": carne, "quantidade": "5", "custo_unitario_centavos": 2600 },
        ] }),
    )
    .await
    .assert_redirect_to("/compras");
    assert_eq!(estoque(ze, carne).await?, ("15.000".into(), "2200.0000".into()));
    // Fração: 0,250 kg a R$ 31,00 sobre 15 kg a R$ 22,00 = 2214,7541 centavos por kg.
    comprar(
        &app,
        &gerente,
        json!({ "fornecedor_id": acougue, "itens": [
            { "insumo_id": carne, "quantidade": "0,250", "custo_unitario_centavos": 3100 },
        ] }),
    )
    .await
    .assert_redirect_to("/compras");
    assert_eq!(estoque(ze, carne).await?, ("15.250".into(), "2214.7541".into()));

    app.get("/compras")
        .with_cookies_from(&gerente)
        .await
        .assert_inertia()
        .component("Compras/Index")
        .has_count("compras", 3)
        .equals("compras.2.fornecedor", "Açougue do Bairro")
        .equals("compras.2.usuario", "Ana Souza")
        .equals("compras.2.total_centavos", 23000)
        .has_count("compras.2.itens", 2)
        .equals("compras.2.itens.0.insumo", "Carne moída")
        .equals("compras.2.itens.0.quantidade_milesimos", 10000)
        .equals("compras.2.itens.0.custo_unitario_centavos", 2000)
        .equals("compras.2.itens.1.insumo", "Pão")
        .equals("compras.0.total_centavos", 775)
        .has_count("fornecedores", 1)
        .has_count("insumos", 2);

    let (anterior, custo_anterior) = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "SELECT saldo_anterior::text, custo_medio_anterior_centavos::text FROM itens_da_compra
             ORDER BY id DESC LIMIT 1"
        )
        .select_as::<(String, String)>()
        .await
    })
    .await?
    .remove(0);
    assert_eq!((anterior.as_str(), custo_anterior.as_str()), ("15.000", "2200.0000"));

    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    comprar(
        &app,
        &dono,
        json!({ "fornecedor_id": acougue, "itens": [
            { "insumo_id": pao, "quantidade": "10", "custo_unitario_centavos": 80 },
        ] }),
    )
    .await
    .assert_redirect_to("/compras");
    assert_eq!(estoque(ze, pao).await?, ("50.000".into(), "76.0000".into()));
    Ok(())
}

// CA3: quantidade ou custo menor ou igual a zero impede confirmar; nada muda. Fornecedor e insumo de
// outra loja também não; vendedor e contador não registram compra.
#[laravel::test]
async fn quantidade_ou_custo_invalido_impede_confirmar(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let centro = loja("Hamburgueria Centro").await?;
    let (acougue, carne) = (criar(ze, "fornecedor").await?, criar(ze, "carne").await?);
    let (acougue_do_centro, carne_do_centro) = (criar(centro, "fornecedor").await?, criar(centro, "carne").await?);
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;

    let item = |quantidade: &str, custo: Value| json!({ "insumo_id": carne, "quantidade": quantidade, "custo_unitario_centavos": custo });
    for (itens, mensagem) in [
        (
            json!([item("0", json!(2000))]),
            "A quantidade de cada item precisa ser maior que zero.",
        ),
        (
            json!([item("0,000", json!(2000))]),
            "A quantidade de cada item precisa ser maior que zero.",
        ),
        (
            json!([item("-2", json!(2000))]),
            "Quantidade inválida: use números, como 2 ou 0,150.",
        ),
        (
            json!([item("2", json!(0))]),
            "O custo de cada item precisa ser maior que zero.",
        ),
        (
            json!([item("2", json!(-150))]),
            "O custo de cada item precisa ser maior que zero.",
        ),
        (
            json!([item("2", Value::Null)]),
            "Informe o custo de cada item, como 12,50.",
        ),
        (
            json!([item("3", json!(2000)), item("0", json!(2000))]),
            "A quantidade de cada item precisa ser maior que zero.",
        ),
        (json!([]), "Inclua pelo menos um item na compra."),
        (
            json!([{ "insumo_id": carne_do_centro, "quantidade": "2", "custo_unitario_centavos": 2000 }]),
            "Escolha insumos desta loja.",
        ),
    ] {
        comprar(&app, &gerente, json!({ "fornecedor_id": acougue, "itens": itens }))
            .await
            .assert_invalid_messages(&[("itens", mensagem)]);
    }
    comprar(
        &app,
        &gerente,
        json!({ "fornecedor_id": acougue_do_centro, "itens": [item("2", json!(2000))] }),
    )
    .await
    .assert_invalid_messages(&[("fornecedor_id", "Escolha um fornecedor desta loja.")]);
    assert_eq!(quantas_compras(ze).await?, 0);
    assert_eq!(estoque(ze, carne).await?, ("0.000".into(), "0.0000".into()));
    assert_eq!(
        estoque(centro, carne_do_centro).await?,
        ("0.000".into(), "0.0000".into())
    );

    // O banco também recusa item com quantidade ou custo zerado.
    let compra = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "INSERT INTO compras (tenant_id, fornecedor_id, usuario_id, created_at, updated_at)
             VALUES ({ze}, {acougue}, (SELECT min(id) FROM users), now(), now()) RETURNING id"
        )
        .scalar::<i64>()
        .await
    })
    .await?
    .expect("compra");
    for (quantidade, custo) in [(0_i64, 100_i64), (1, 0)] {
        let erro = em_loja(ze, async |tx| {
            db::query!(
                tx,
                "INSERT INTO itens_da_compra (tenant_id, compra_id, insumo_id, quantidade, custo_unitario_centavos,
                                              saldo_anterior, custo_medio_anterior_centavos, created_at, updated_at)
                 VALUES ({ze}, {compra}, {carne}, {quantidade}, {custo}, 0, 0, now(), now())"
            )
            .insert()
            .await
        })
        .await
        .expect_err("item inválido");
        assert!(db::is_check_violation(&erro), "{erro:?}");
    }

    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    app.get("/compras")
        .with_cookies_from(&vendedor)
        .await
        .assert_forbidden();
    comprar(
        &app,
        &vendedor,
        json!({ "fornecedor_id": acougue, "itens": [item("2", json!(2000))] }),
    )
    .await
    .assert_forbidden();
    let contador = entrar(&app, "contador@lancheiro.test").await;
    let contador = app
        .post("/lojas/ativa")
        .with_cookies_from(&contador)
        .form([("loja_id", ze.to_string())])
        .await;
    app.get("/compras")
        .with_cookies_from(&contador)
        .await
        .assert_forbidden();
    assert_eq!(estoque(ze, carne).await?, ("0.000".into(), "0.0000".into()));
    Ok(())
}

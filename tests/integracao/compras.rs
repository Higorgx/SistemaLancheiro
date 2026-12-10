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

// H117: a compra a prazo vira conta a pagar do fornecedor, com o total da compra, na mesma
// transação; a compra mostra a conta e a conta mostra a compra. Paga na hora, não lança conta.
#[laravel::test]
async fn compra_a_prazo_lanca_a_conta_a_pagar(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let (fornecedor, carne) = (criar(ze, "fornecedor").await?, criar(ze, "carne").await?);
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    let item = json!([{ "insumo_id": carne, "quantidade": "2,5", "custo_unitario_centavos": 3000 }]);

    comprar(&app, &gerente, json!({ "fornecedor_id": fornecedor, "itens": item }))
        .await
        .assert_redirect_to("/compras");
    comprar(
        &app,
        &gerente,
        json!({ "fornecedor_id": fornecedor, "itens": item, "vencimento": "2027-01-10" }),
    )
    .await
    .assert_redirect_to("/compras");

    let contas = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "SELECT origem, valor_centavos, vencimento::text, status, compra_id FROM contas WHERE tipo = 'pagar'"
        )
        .select_as::<(String, i64, String, String, Option<i64>)>()
        .await
    })
    .await?;
    assert_eq!(contas.len(), 1, "só a compra a prazo lança conta");
    let (origem, valor, vencimento, status, compra) = contas[0].clone();
    assert_eq!(
        (origem.as_str(), valor, vencimento.as_str(), status.as_str()),
        ("Compra de Açougue do Bairro", 7500, "2027-01-10", "aberta")
    );

    let lista = app.get("/compras").with_cookies_from(&gerente).await.assert_inertia();
    lista
        .equals("compras.0.id", compra.expect("compra"))
        .equals("compras.0.vencimento", "2027-01-10")
        .equals("compras.1.conta_id", Value::Null);
    let proprietario = entrar(&app, "proprietario@lancheriadoze.test").await;
    app.get("/contas")
        .with_cookies_from(&proprietario)
        .await
        .assert_inertia()
        .equals("contas.0.compra_id", compra.expect("compra"));

    comprar(
        &app,
        &gerente,
        json!({ "fornecedor_id": fornecedor, "itens": item, "vencimento": "10/01/2027" }),
    )
    .await
    .assert_invalid(&["vencimento"]);
    Ok(())
}

// H118: a página do fornecedor lista as compras dele e o último custo de cada insumo com o da compra
// anterior; fornecedor de outra loja responde 404.
#[laravel::test]
async fn fornecedor_mostra_as_compras_e_o_custo_por_insumo(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let (fornecedor, carne, pao) = (
        criar(ze, "fornecedor").await?,
        criar(ze, "carne").await?,
        criar(ze, "pao").await?,
    );
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    for (insumo, custo) in [(carne, 3000), (pao, 80), (carne, 3300)] {
        comprar(
            &app,
            &gerente,
            json!({ "fornecedor_id": fornecedor,
                    "itens": [{ "insumo_id": insumo, "quantidade": "1", "custo_unitario_centavos": custo }] }),
        )
        .await
        .assert_redirect_to("/compras");
    }

    app.get(&format!("/fornecedores/{fornecedor}"))
        .with_cookies_from(&gerente)
        .await
        .assert_inertia()
        .component("Fornecedores/Show")
        .equals("fornecedor.nome", "Açougue do Bairro")
        .has_count("compras", 3)
        .equals("compras.0.total_centavos", 3300)
        .has_count("custos", 2)
        .equals("custos.0.insumo", "Carne moída")
        .equals("custos.0.ultimo_centavos", 3300)
        .equals("custos.0.anterior_centavos", 3000)
        .equals("custos.1.insumo", "Pão")
        .equals("custos.1.anterior_centavos", Value::Null);

    let centro = entrar(&app, "gerente@hamburgueriacentro.test").await;
    app.get(&format!("/fornecedores/{fornecedor}"))
        .with_cookies_from(&centro)
        .await
        .assert_not_found();
    Ok(())
}

// H148: a conta a pagar aponta para o fornecedor; a compra a prazo já nasce ligada, a conta lançada
// à mão pode escolher o fornecedor (sem texto, leva o nome dele) e a página do fornecedor mostra
// o que a loja deve a ele.
#[laravel::test]
async fn conta_a_pagar_ligada_ao_fornecedor(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let (fornecedor, carne) = (criar(ze, "fornecedor").await?, criar(ze, "carne").await?);
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    let item = json!([{ "insumo_id": carne, "quantidade": "2,5", "custo_unitario_centavos": 3000 }]);
    comprar(
        &app,
        &gerente,
        json!({ "fornecedor_id": fornecedor, "itens": item, "vencimento": "2027-01-10" }),
    )
    .await
    .assert_redirect_to("/compras");

    let lancar = |dados: serde_json::Value| {
        app.post("/contas")
            .with_cookies_from(&gerente)
            .header("referer", "/contas")
            .json(&dados)
    };
    let base = json!({ "tipo": "pagar", "valor_centavos": 2000, "vencimento": "2027-02-05", "parcelas": 1 });
    let com = |extra: serde_json::Value| {
        let mut dados = base.clone();
        dados
            .as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        dados
    };
    lancar(com(json!({ "fornecedor_id": fornecedor })))
        .await
        .assert_redirect_to("/contas");
    lancar(com(json!({}))).await.assert_invalid(&["origem"]);
    lancar(com(json!({ "fornecedor_id": 999_999 })))
        .await
        .assert_invalid(&["fornecedor_id"]);
    lancar(com(json!({ "tipo": "receber", "fornecedor_id": fornecedor })))
        .await
        .assert_invalid(&["fornecedor_id"]);

    let contas = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "SELECT origem, fornecedor_id FROM contas WHERE tipo = 'pagar' ORDER BY id"
        )
        .select_as::<(String, Option<i64>)>()
        .await
    })
    .await?;
    assert_eq!(
        contas,
        vec![
            ("Compra de Açougue do Bairro".to_string(), Some(fornecedor)),
            ("Açougue do Bairro".to_string(), Some(fornecedor)),
        ]
    );

    let pagina = app
        .get(&format!("/fornecedores/{fornecedor}"))
        .with_cookies_from(&gerente)
        .await
        .assert_inertia();
    let devido: i64 = pagina
        .prop("contas")
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(|conta| conta["saldo_centavos"].as_i64().unwrap())
        .sum();
    assert_eq!(devido, 7500 + 2000);
    Ok(())
}

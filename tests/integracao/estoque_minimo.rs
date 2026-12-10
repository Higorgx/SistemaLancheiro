// H58: estoque mínimo e estoque insuficiente (RF-13 CA5, erro). Saldo abaixo do mínimo gera alerta
// na retaguarda; a loja escolhe bloquear ou avisar quando falta estoque em venda com internet (D-52).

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

/// Pão (5 de mínimo 10), Carne (3 kg de mínimo 2) e Lata (-1, mínimo 0).
async fn insumos(loja: i64) -> laravel::Result<Vec<i64>> {
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "INSERT INTO insumos (tenant_id, nome, unidade, saldo, minimo, created_at, updated_at) VALUES
                ({loja}, 'Pão', 'un', 5, 10, now(), now()), ({loja}, 'Carne', 'kg', 3, 2, now(), now()),
                ({loja}, 'Lata', 'un', -1, 0, now(), now())
             RETURNING id"
        )
        .select_as::<(i64,)>()
        .await
        .map(|linhas| linhas.into_iter().map(|(id,)| id).collect())
    })
    .await
}

// CA1: saldo abaixo do mínimo aparece na tela Insumos e no Painel de quem vê o estoque.
// H114: a compra traz o que falta de cada insumo.
#[laravel::test]
async fn saldo_abaixo_do_minimo_gera_alerta_na_retaguarda(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let ids = insumos(ze).await?;
    let (pao, lata) = (ids[0], ids[2]);
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;

    app.get("/insumos")
        .with_cookies_from(&gerente)
        .await
        .assert_inertia()
        .has_count("abaixo_do_minimo", 1)
        .equals("abaixo_do_minimo.0", pao)
        .has_count("insuficientes", 1)
        .equals("insuficientes.0", lata);
    app.get("/")
        .with_cookies_from(&gerente)
        .await
        .assert_inertia()
        .load_deferred_props()
        .await
        .equals("situacao.estoque_baixo", 2);

    // H114 CA2: a compra sugere o que falta para chegar ao mínimo; quem está acima não pede nada.
    let compras = app.get("/compras").with_cookies_from(&gerente).await.assert_inertia();
    let falta = |nome: &str| {
        compras
            .prop("insumos")
            .and_then(Value::as_array)
            .and_then(|lista| lista.iter().find(|insumo| insumo["nome"] == nome))
            .and_then(|insumo| insumo["falta_milesimos"].as_i64())
    };
    assert_eq!(
        (falta("Pão"), falta("Carne"), falta("Lata")),
        (Some(5000), Some(0), Some(1000))
    );

    // O saldo que chega ao mínimo tira o alerta.
    em_loja(ze, async |tx| {
        db::query!(tx, "UPDATE insumos SET saldo = 10 WHERE id = {pao}")
            .update()
            .await
    })
    .await?;
    app.get("/insumos")
        .with_cookies_from(&gerente)
        .await
        .assert_inertia()
        .has_count("abaixo_do_minimo", 0);
    app.get("/")
        .with_cookies_from(&gerente)
        .await
        .assert_inertia()
        .load_deferred_props()
        .await
        .equals("situacao.estoque_baixo", 1);

    // Quem não vê o estoque não recebe a contagem.
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    app.get("/")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .load_deferred_props()
        .await
        .equals("situacao.estoque_baixo", Value::Null);
    Ok(())
}

// CA2: a configuração da loja escolhe bloquear ou avisar; a conferência do PDV diz o que falta e a
// regra. Só o Proprietário muda a regra.
#[laravel::test]
async fn loja_escolhe_bloquear_ou_avisar_estoque_insuficiente(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    insumos(ze).await?;
    let id = async |sql: &'static str| -> laravel::Result<i64> {
        Ok(em_loja(ze, async move |tx| match sql {
            "combo" => {
                db::query!(tx, "SELECT id FROM produtos WHERE nome = 'Combo X-Burger'")
                    .scalar::<i64>()
                    .await
            }
            "salada" => {
                db::query!(tx, "SELECT id FROM produtos WHERE nome = 'X-Salada'")
                    .scalar::<i64>()
                    .await
            }
            "bacon" => {
                db::query!(tx, "SELECT min(id) FROM opcoes WHERE nome = 'Bacon'")
                    .scalar::<i64>()
                    .await
            }
            _ => {
                db::query!(tx, "SELECT min(id) FROM opcoes WHERE nome = 'Refrigerante lata'")
                    .scalar::<i64>()
                    .await
            }
        })
        .await?
        .expect(sql))
    };
    let (combo, salada, bacon, lata) = (
        id("combo").await?,
        id("salada").await?,
        id("bacon").await?,
        id("lata").await?,
    );
    // X-Salada: 1 pão e 0,200 kg de carne; Bacon: 1 pão a mais (para a conta ficar visível);
    // Refrigerante lata: 1 lata; X-Burger (no combo): 1 pão.
    em_loja(ze, async |tx| {
        db::query!(
            tx,
            "INSERT INTO itens_da_ficha (tenant_id, produto_id, opcao_id, insumo_id, quantidade, created_at, updated_at)
             SELECT {ze}, p.id, NULL, i.id, f.quantidade, now(), now()
             FROM (VALUES ('X-Salada', 'Pão', 1.0), ('X-Salada', 'Carne', 0.200), ('Refrigerante lata', 'Lata', 1.0),
                          ('X-Burger', 'Pão', 1.0)) AS f (produto, insumo, quantidade)
             JOIN produtos p ON p.nome = f.produto JOIN insumos i ON i.nome = f.insumo"
        )
        .insert()
        .await?;
        db::query!(
            tx,
            "INSERT INTO itens_da_ficha (tenant_id, opcao_id, insumo_id, quantidade, created_at, updated_at)
             SELECT {ze}, {bacon}, id, 1, now(), now() FROM insumos WHERE nome = 'Pão'"
        )
        .insert()
        .await
    })
    .await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let conferir = async |pedido: Value| -> Value {
        let resposta = app
            .post("/estoque/conferencia")
            .with_cookies_from(&vendedor)
            .json(&json!({ "itens": pedido }))
            .await;
        resposta.assert_ok();
        resposta.json()
    };

    // Começa em avisar. 2 X-Salada com bacon (4 pães, 0,4 kg de carne) e 1 combo com lata (1 pão, 1 lata):
    // faltam 0 pão (5 de 5), 2 latas (precisa 1 e tem -1); carne sobra.
    let pedido = json!([
        { "produto_id": salada, "quantidade": 2, "opcoes": [bacon] },
        { "produto_id": combo, "quantidade": 1, "opcoes": [lata] },
    ]);
    let resposta = conferir(pedido.clone()).await;
    assert_eq!(resposta["regra"], "avisar");
    assert_eq!(
        resposta["faltas"],
        json!([{ "insumo": "Lata", "unidade": "un", "falta_milesimos": 2000 }])
    );
    let mais_um = json!([{ "produto_id": salada, "quantidade": 3, "opcoes": [bacon] }]);
    assert_eq!(
        conferir(mais_um).await["faltas"],
        json!([{ "insumo": "Pão", "unidade": "un", "falta_milesimos": 1000 }])
    );
    assert_eq!(
        conferir(json!([{ "produto_id": salada, "quantidade": 1 }])).await["faltas"],
        json!([])
    );

    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    let mudar = async |sessao: &TestResponse, regra: &str| {
        app.put("/regra-de-estoque")
            .with_cookies_from(sessao)
            .header("referer", "/insumos")
            .json(&json!({ "regra": regra }))
            .await
    };
    mudar(&dono, "bloquear").await.assert_redirect_to("/insumos");
    assert_eq!(conferir(pedido.clone()).await["regra"], "bloquear");
    // O PDV também recebe a regra: com bloquear, conferência com erro do servidor não deixa vender.
    app.get("/pdv")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .equals("regra_de_estoque", "bloquear");
    app.get("/insumos")
        .with_cookies_from(&dono)
        .await
        .assert_inertia()
        .equals("regra", "bloquear")
        .equals("pode_configurar", true);
    mudar(&dono, "ignorar")
        .await
        .assert_invalid_messages(&[("regra", "Escolha avisar ou bloquear.")]);

    // Gerente vê a regra, mas não muda: é configuração da loja.
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    mudar(&gerente, "avisar").await.assert_forbidden();
    app.get("/insumos")
        .with_cookies_from(&gerente)
        .await
        .assert_inertia()
        .equals("regra", "bloquear")
        .equals("pode_configurar", false);
    mudar(&dono, "avisar").await.assert_redirect_to("/insumos");
    assert_eq!(conferir(pedido).await["regra"], "avisar");
    app.get("/pdv")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .equals("regra_de_estoque", "avisar");

    // A regra é da loja: a outra loja continua em avisar e não vê os insumos daqui.
    let centro = entrar(&app, "proprietario@hamburgueriacentro.test").await;
    mudar(&centro, "bloquear").await.assert_redirect_to("/insumos");
    let regra_do_ze = em_loja(ze, async |tx| {
        db::query!(tx, "SELECT estoque_insuficiente FROM configuracoes_loja")
            .scalar::<String>()
            .await
    })
    .await?;
    assert_eq!(regra_do_ze.as_deref(), Some("avisar"));

    // A venda que chega pela fila nunca é bloqueada (arquitetura 8.6), mesmo com a regra bloquear.
    mudar(&dono, "bloquear").await.assert_redirect_to("/insumos");
    let versao = app.get("/sync/catalogo").with_cookies_from(&vendedor).await.json()["versao"].clone();
    let refri = em_loja(ze, async |tx| {
        db::query!(tx, "SELECT id FROM produtos WHERE nome = 'Refrigerante lata'")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("refri");
    let resposta = app
        .post("/sync/eventos")
        .with_cookies_from(&vendedor)
        .json(&json!({ "eventos": [{
            "id": "0195f4a0-0000-7000-8000-000000580001", "loja": ze, "tipo": "venda_criada", "aparelho": "A1B2",
            "sequencia": 1, "criado_em": "2026-12-08T21:00:00-03:00",
            "dados": { "numero": "A1B2-0581", "catalogo_versao": versao, "total_centavos": 700,
                       "itens": [{ "produto_id": refri, "quantidade": 1, "preco_centavos": 700 }] },
        }] }))
        .await;
    resposta.assert_ok();
    assert_eq!(resposta.json()[0]["estado"], "confirmado");
    let lata_agora = em_loja(ze, async |tx| {
        db::query!(tx, "SELECT saldo::text FROM insumos WHERE nome = 'Lata'")
            .scalar::<String>()
            .await
    })
    .await?;
    assert_eq!(lata_agora.as_deref(), Some("-2.000"));

    // O contador não vende: não confere estoque do PDV.
    let contador = entrar(&app, "contador@lancheiro.test").await;
    let contador = app
        .post("/lojas/ativa")
        .with_cookies_from(&contador)
        .form([("loja_id", ze.to_string())])
        .await;
    app.post("/estoque/conferencia")
        .with_cookies_from(&contador)
        .json(&json!({ "itens": [] }))
        .await
        .assert_forbidden();
    Ok(())
}

// H144: o consumo médio dos últimos 14 dias diz quanto o saldo dura; o que acaba em até 3 dias entra
// na compra sugerida com o bastante para 7 dias, mesmo acima do mínimo.
#[laravel::test]
async fn consumo_diz_quanto_dura_e_entra_na_compra(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let carne = insumos(ze).await?[1];
    // 14 kg de perda em 14 dias: 1 kg por dia. O que é mais antigo e o ajuste não contam.
    em_loja(ze, async |tx| {
        db::query!(
            tx,
            "INSERT INTO movimentos_de_estoque (tenant_id, insumo_id, tipo, quantidade, saldo_anterior, motivo,
                                               usuario_id, created_at, updated_at)
             SELECT {ze}, {carne}, tipo, quantidade, 0, 'teste', (SELECT min(id) FROM users), quando, quando
             FROM (VALUES ('perda', -10, now() - interval '1 day'), ('perda', -4, now() - interval '13 days'),
                          ('perda', -100, now() - interval '20 days'), ('ajuste', -50, now()))
                  AS m (tipo, quantidade, quando)"
        )
        .update()
        .await
    })
    .await?;
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    let pagina = app.get("/insumos").with_cookies_from(&gerente).await.assert_inertia();
    let consumo = |nome: &str| {
        pagina
            .prop("insumos")
            .and_then(Value::as_array)
            .and_then(|lista| lista.iter().find(|insumo| insumo["nome"] == nome))
            .and_then(|insumo| insumo["consumo_dia_milesimos"].as_i64())
    };
    assert_eq!((consumo("Carne"), consumo("Pão")), (Some(1000), Some(0)));

    // Carne: 3 kg, acima do mínimo de 2, mas dura 3 dias; para 7 dias faltam 4 kg.
    let compras = app.get("/compras").with_cookies_from(&gerente).await.assert_inertia();
    let carne_na_compra = compras
        .prop("insumos")
        .and_then(Value::as_array)
        .and_then(|lista| lista.iter().find(|insumo| insumo["nome"] == "Carne"))
        .and_then(|insumo| insumo["falta_milesimos"].as_i64());
    assert_eq!(carne_na_compra, Some(4000));

    // Com saldo para mais de 3 dias, a compra não pede nada.
    em_loja(ze, async |tx| {
        db::query!(tx, "UPDATE insumos SET saldo = 4 WHERE id = {carne}")
            .update()
            .await
    })
    .await?;
    let compras = app.get("/compras").with_cookies_from(&gerente).await.assert_inertia();
    let carne_na_compra = compras
        .prop("insumos")
        .and_then(Value::as_array)
        .and_then(|lista| lista.iter().find(|insumo| insumo["nome"] == "Carne"))
        .and_then(|insumo| insumo["falta_milesimos"].as_i64());
    assert_eq!(carne_na_compra, Some(0));
    Ok(())
}

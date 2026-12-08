// H40: vendedor só opera o caixa que abriu; gerente e proprietário operam qualquer um; contador não
// opera caixa (RF-09, matriz "Caixa: apenas caixa atribuído").

mod comum;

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

async fn abrir(app: &Application, sessao: &TestResponse, aparelho: &str) {
    app.post("/caixas")
        .with_cookies_from(sessao)
        .json(&json!({ "aparelho": aparelho, "valor_inicial_centavos": 0 }))
        .await
        .assert_redirect_to("/caixa");
}

async fn caixa(loja: i64, aparelho: &str) -> laravel::Result<i64> {
    let aparelho = aparelho.to_string();
    Ok(em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT id FROM caixas WHERE aparelho = {aparelho} AND fechado_em IS NULL"
        )
        .scalar::<i64>()
        .await
    })
    .await?
    .expect("caixa"))
}

fn evento(id: u32, loja: i64, aparelho: &str, tipo: &str, dados: Value) -> Value {
    json!({
        "id": format!("0195f4a0-0000-7000-8000-{id:012}"),
        "loja": loja,
        "tipo": tipo,
        "aparelho": aparelho,
        "sequencia": id,
        "criado_em": "2026-12-08T23:00:00-03:00",
        "dados": dados,
    })
}

async fn enviar(app: &Application, sessao: &TestResponse, eventos: Vec<Value>) -> Vec<Value> {
    let resposta = app
        .post("/sync/eventos")
        .with_cookies_from(sessao)
        .json(&json!({ "eventos": eventos }))
        .await;
    resposta.assert_ok();
    resposta.json().as_array().unwrap().clone()
}

fn sangria(id: u32, loja: i64, aparelho: &str) -> Value {
    evento(
        id,
        loja,
        aparelho,
        "movimento_caixa",
        json!({ "tipo": "sangria", "valor_centavos": 100, "motivo": "Teste" }),
    )
}

/// Venda de um refrigerante no aparelho, confirmada por quem a envia, e o pagamento em dinheiro.
async fn venda_e_pagamento(
    app: &Application,
    sessao: &TestResponse,
    loja: i64,
    aparelho: &str,
    base: u32,
) -> (Value, Value) {
    let catalogo = app.get("/sync/catalogo").with_cookies_from(sessao).await.json();
    let refri = catalogo["produtos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|produto| produto["nome"] == "Refrigerante lata")
        .unwrap()
        .clone();
    let preco = refri["preco_centavos"].as_i64().unwrap();
    let venda = evento(
        base,
        loja,
        aparelho,
        "venda_criada",
        json!({
            "numero": format!("{aparelho}-{base:04}"),
            "catalogo_versao": catalogo["versao"],
            "total_centavos": preco,
            "itens": [{ "produto_id": refri["id"], "quantidade": 1, "preco_centavos": preco }],
        }),
    );
    let pagamento = evento(
        base + 1,
        loja,
        aparelho,
        "pagamento_registrado",
        json!({ "venda": venda["id"], "partes": [{ "forma": "dinheiro", "valor_centavos": preco }] }),
    );
    (venda, pagamento)
}

fn fechamento() -> Value {
    json!({ "dinheiro_conferido_centavos": 0, "cartao_conferido_centavos": 0, "pendentes": 0 })
}

// CA1: vendedor não movimenta, recebe nem fecha caixa de outro usuário; gerente e proprietário podem.
#[laravel::test]
async fn vendedor_so_opera_o_caixa_que_abriu(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    abrir(&app, &gerente, "GGGG").await;
    abrir(&app, &vendedor, "VVVV").await;
    let do_gerente = caixa(ze, "GGGG").await?;
    let do_vendedor = caixa(ze, "VVVV").await?;

    // No caixa do gerente, o vendedor não movimenta nem recebe.
    let (venda, pagamento) = venda_e_pagamento(&app, &vendedor, ze, "GGGG", 10).await;
    let resultado = enviar(&app, &vendedor, vec![sangria(1, ze, "GGGG"), venda, pagamento]).await;
    assert_eq!(resultado[0]["estado"], "rejeitado");
    assert!(
        resultado[0]["motivo"]
            .as_str()
            .unwrap()
            .starts_with("Este caixa foi aberto por outra pessoa")
    );
    assert_eq!(
        resultado[1]["estado"], "confirmado",
        "a venda em si é do vendedor: {resultado:?}"
    );
    assert_eq!(resultado[2]["estado"], "rejeitado");
    assert!(
        resultado[2]["motivo"]
            .as_str()
            .unwrap()
            .starts_with("Este caixa foi aberto por outra pessoa")
    );

    // Nem fecha; e o PDV dele só oferece o caixa que ele abriu.
    app.post(&format!("/caixas/{do_gerente}/fechamento"))
        .with_cookies_from(&vendedor)
        .json(&fechamento())
        .await
        .assert_forbidden();
    app.get("/pdv")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .equals("caixas_abertos", json!(["VVVV"]));
    app.get("/caixa")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .equals("opera_qualquer_caixa", false);

    // No próprio caixa, o vendedor opera.
    let proprio = enviar(&app, &vendedor, vec![sangria(20, ze, "VVVV")]).await;
    assert_eq!(proprio[0]["estado"], "confirmado", "{proprio:?}");

    // Gerente opera o caixa do vendedor; o proprietário opera e fecha o do gerente.
    let (venda, pagamento) = venda_e_pagamento(&app, &gerente, ze, "VVVV", 30).await;
    let do_gerente_no_vendedor = enviar(&app, &gerente, vec![sangria(40, ze, "VVVV"), venda, pagamento]).await;
    assert!(
        do_gerente_no_vendedor
            .iter()
            .all(|resultado| resultado["estado"] == "confirmado"),
        "{do_gerente_no_vendedor:?}"
    );
    app.get("/pdv")
        .with_cookies_from(&gerente)
        .await
        .assert_inertia()
        .has_count("caixas_abertos", 2);
    app.post(&format!("/caixas/{do_vendedor}/fechamento"))
        .with_cookies_from(&gerente)
        .json(&fechamento())
        .await
        .assert_redirect_to("/caixa");
    // O proprietário também movimenta e recebe no caixa de outra pessoa.
    let (venda, pagamento) = venda_e_pagamento(&app, &dono, ze, "GGGG", 50).await;
    let do_dono_no_gerente = enviar(&app, &dono, vec![sangria(60, ze, "GGGG"), venda, pagamento]).await;
    assert!(
        do_dono_no_gerente
            .iter()
            .all(|resultado| resultado["estado"] == "confirmado"),
        "{do_dono_no_gerente:?}"
    );
    app.post(&format!("/caixas/{do_gerente}/fechamento"))
        .with_cookies_from(&dono)
        .json(&fechamento())
        .await
        .assert_redirect_to("/caixa");

    Ok(())
}

// CA2: contador não opera caixa.
#[laravel::test]
async fn contador_nao_opera_caixa(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    abrir(&app, &gerente, "GGGG").await;
    let do_gerente = caixa(ze, "GGGG").await?;

    let contador = entrar(&app, "contador@lancheiro.test").await;
    let contador = app
        .post("/lojas/ativa")
        .with_cookies_from(&contador)
        .form([("loja_id", ze.to_string())])
        .await;
    app.get("/caixa").with_cookies_from(&contador).await.assert_forbidden();
    app.post("/caixas")
        .with_cookies_from(&contador)
        .json(&json!({ "aparelho": "CCCC", "valor_inicial_centavos": 0 }))
        .await
        .assert_forbidden();
    app.post(&format!("/caixas/{do_gerente}/fechamento"))
        .with_cookies_from(&contador)
        .json(&fechamento())
        .await
        .assert_forbidden();
    app.post("/sync/eventos")
        .with_cookies_from(&contador)
        .json(&json!({ "eventos": [sangria(1, ze, "GGGG")] }))
        .await
        .assert_forbidden();

    let movimentos = em_loja(ze, async |tx| {
        db::query!(tx, "SELECT count(*)::bigint FROM movimentos_do_caixa")
            .scalar::<i64>()
            .await
    })
    .await?;
    assert_eq!(movimentos, Some(0));

    Ok(())
}

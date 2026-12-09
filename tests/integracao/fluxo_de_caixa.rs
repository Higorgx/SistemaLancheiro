// H86: despesas e fluxo de caixa por período (RF-20 CA4). O fluxo do dia soma o que as vendas
// receberam, as baixas das contas a receber e a pagar e as despesas.

use crate::comum;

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

async fn ze() -> laravel::Result<i64> {
    Ok(na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM lojas WHERE nome = 'Lancheria do Zé'")
            .scalar::<i64>()
            .await
    })
    .await?
    .unwrap())
}

/// Vende dois refrigerantes em dinheiro no dia 08/12 e devolve o valor recebido.
async fn vender(app: &Application, loja: i64) -> laravel::Result<i64> {
    let vendedor = entrar(app, "vendedor@lancheriadoze.test").await;
    app.post("/caixas")
        .with_cookies_from(&vendedor)
        .json(&json!({ "aparelho": "A1B2", "valor_inicial_centavos": 10000 }))
        .await
        .assert_redirect();
    let catalogo = app.get("/sync/catalogo").with_cookies_from(&vendedor).await.json();
    let refri = catalogo["produtos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|produto| produto["nome"] == "Refrigerante lata")
        .unwrap()
        .clone();
    let total = 2 * refri["preco_centavos"].as_i64().unwrap();
    let venda = "0195f4a0-0000-7000-8000-000000860001";
    let eventos = json!({ "eventos": [
        { "id": venda, "loja": loja, "tipo": "venda_criada", "aparelho": "A1B2", "sequencia": 1,
          "criado_em": "2026-12-08T20:00:00-03:00",
          "dados": { "numero": "A1B2-0001", "catalogo_versao": catalogo["versao"], "total_centavos": total,
                     "itens": [{ "produto_id": refri["id"], "quantidade": 2, "preco_centavos": refri["preco_centavos"] }] } },
        { "id": "0195f4a0-0000-7000-8000-000000860002", "loja": loja, "tipo": "pagamento_registrado",
          "aparelho": "A1B2", "sequencia": 2, "criado_em": "2026-12-08T20:00:00-03:00",
          "dados": { "venda": venda, "partes": [
              { "forma": "dinheiro", "valor_centavos": total, "recebido_centavos": total }] } },
    ] });
    let resposta = app
        .post("/sync/eventos")
        .with_cookies_from(&vendedor)
        .json(&eventos)
        .await;
    resposta.assert_ok();
    assert!(
        resposta
            .json()
            .as_array()
            .unwrap()
            .iter()
            .all(|resultado| resultado["estado"] == "confirmado"),
        "{:?}",
        resposta.json()
    );
    Ok(total)
}

/// Lança uma conta e dá baixa de `baixa` nela no dia 08/12.
async fn conta_com_baixa(app: &Application, sessao: &TestResponse, loja: i64, tipo: &str, valor: i64, baixa: i64) {
    app.post("/contas")
        .with_cookies_from(sessao)
        .json(
            &json!({ "tipo": tipo, "origem": format!("Conta {tipo}"), "valor_centavos": valor,
                       "vencimento": "2026-12-08", "parcelas": 1 }),
        )
        .await
        .assert_redirect();
    let tipo = tipo.to_string();
    let conta = em_loja(loja, async |tx| {
        db::query!(tx, "SELECT max(id) FROM contas WHERE tipo = {tipo}")
            .scalar::<i64>()
            .await
    })
    .await
    .unwrap()
    .unwrap();
    app.post(&format!("/contas/{conta}/baixas"))
        .with_cookies_from(sessao)
        .json(&json!({ "valor_centavos": baixa, "pago_em": "2026-12-08" }))
        .await
        .assert_redirect();
}

// CA1: despesa com categoria, valor e data; o Contador vê, mas não lança.
#[laravel::test]
async fn despesa_tem_categoria_valor_e_data(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    app.post("/despesas")
        .with_cookies_from(&gerente)
        .header("referer", "/fluxo-de-caixa")
        .json(&json!({ "categoria": "", "valor_centavos": 0, "data": "ontem" }))
        .await
        .assert_invalid(&["categoria", "valor_centavos", "data"]);
    app.post("/despesas")
        .with_cookies_from(&gerente)
        .json(
            &json!({ "categoria": "Aluguel", "descricao": "Dezembro", "valor_centavos": 150000, "data": "2026-12-05" }),
        )
        .await
        .assert_redirect();

    let loja = ze().await?;
    let contadora = comum::criar_usuario_com_senha("Carla Contadora", "contadora@lancheriadoze.test").await?;
    let contadora_id = contadora.id as i64;
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "INSERT INTO vinculos_loja_usuario (tenant_id, usuario_id, perfil_id, created_at, updated_at)
             VALUES ({loja}, {contadora_id}, (SELECT id FROM perfis WHERE chave = 'contador'), now(), now())"
        )
        .insert()
        .await
    })
    .await?;
    let contadora = app
        .post("/login")
        .form([
            ("email", "contadora@lancheriadoze.test"),
            ("password", "senha-forte-123"),
        ])
        .await;
    app.post("/despesas")
        .with_cookies_from(&contadora)
        .json(&json!({ "categoria": "Luz", "valor_centavos": 100, "data": "2026-12-05" }))
        .await
        .assert_forbidden();
    app.get("/fluxo-de-caixa?de=2026-12-01&ate=2026-12-31")
        .with_cookies_from(&contadora)
        .await
        .assert_inertia()
        .component("FluxoDeCaixa/Index")
        .equals("pode_lancar", false)
        .has_count("despesas", 1)
        .equals("despesas.0.categoria", "Aluguel")
        .equals("despesas.0.data", "2026-12-05")
        .equals("categorias.0", "Aluguel");

    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    app.get("/fluxo-de-caixa")
        .with_cookies_from(&vendedor)
        .await
        .assert_forbidden();
    Ok(())
}

// CA2: o fluxo do período combina recebimentos das vendas, baixas das contas e despesas.
#[laravel::test]
async fn fluxo_combina_vendas_contas_e_despesas(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = ze().await?;
    let vendas = vender(&app, loja).await?;
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    conta_com_baixa(&app, &gerente, loja, "receber", 10000, 4000).await;
    conta_com_baixa(&app, &gerente, loja, "pagar", 5000, 5000).await;
    for (valor, data) in [(2500, "2026-12-08"), (1000, "2026-12-09")] {
        app.post("/despesas")
            .with_cookies_from(&gerente)
            .json(&json!({ "categoria": "Gás", "valor_centavos": valor, "data": data }))
            .await
            .assert_redirect();
    }

    let entradas = vendas + 4000;
    app.get("/fluxo-de-caixa?de=2026-12-08&ate=2026-12-08")
        .with_cookies_from(&gerente)
        .await
        .assert_inertia()
        .has_count("dias", 1)
        .equals("dias.0.dia", "2026-12-08")
        .equals("dias.0.vendas_centavos", vendas)
        .equals("dias.0.recebimentos_centavos", 4000)
        .equals("dias.0.pagamentos_centavos", 5000)
        .equals("dias.0.despesas_centavos", 2500)
        .equals("totais.entradas_centavos", entradas)
        .equals("totais.saidas_centavos", 7500)
        .equals("totais.saldo_centavos", entradas - 7500)
        .has_count("despesas", 1);

    app.get("/fluxo-de-caixa?de=2026-12-08&ate=2026-12-09")
        .with_cookies_from(&gerente)
        .await
        .assert_inertia()
        .has_count("dias", 2)
        .equals("totais.saidas_centavos", 8500);
    Ok(())
}

// H38: receber venda em dinheiro com troco, cartão manual e misto (RF-10 CA1 a CA4, RF-09 erro de
// caixa fechado). As regras do pagamento têm teste de unidade em src/pagamentos.rs.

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

fn id_de(catalogo: &Value, nome: &str) -> i64 {
    catalogo["produtos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|produto| produto["nome"] == nome)
        .and_then(|produto| produto["id"].as_i64())
        .unwrap_or_else(|| panic!("{nome}"))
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

fn evento(id: &str, loja: i64, tipo: &str, sequencia: i64, dados: Value) -> Value {
    json!({
        "id": id,
        "loja": loja,
        "tipo": tipo,
        "aparelho": "A1B2",
        "sequencia": sequencia,
        "criado_em": "2026-12-08T19:00:00-03:00",
        "dados": dados,
    })
}

/// Confirma uma venda de dois refrigerantes e um pudim e devolve o total.
async fn vender(app: &Application, sessao: &TestResponse, loja: i64, uuid: &str, sequencia: i64) -> i64 {
    let resposta = app.get("/sync/catalogo").with_cookies_from(sessao).await;
    resposta.assert_ok();
    let catalogo = resposta.json();
    let refri = id_de(&catalogo, "Refrigerante lata");
    let pudim = id_de(&catalogo, "Pudim");
    let preco = |id: i64| {
        catalogo["produtos"]
            .as_array()
            .unwrap()
            .iter()
            .find(|produto| produto["id"] == id)
            .and_then(|produto| produto["preco_centavos"].as_i64())
            .unwrap()
    };
    let total = 2 * preco(refri) + preco(pudim);
    let resultado = enviar(
        app,
        sessao,
        vec![evento(
            uuid,
            loja,
            "venda_criada",
            sequencia,
            json!({
                "numero": format!("A1B2-{sequencia:04}"),
                "catalogo_versao": catalogo["versao"],
                "total_centavos": total,
                "itens": [
                    { "produto_id": refri, "quantidade": 2, "preco_centavos": preco(refri) },
                    { "produto_id": pudim, "quantidade": 1, "preco_centavos": preco(pudim) },
                ],
            }),
        )],
    )
    .await;
    assert_eq!(resultado[0]["estado"], "confirmado", "{resultado:?}");
    total
}

fn pagar(id: &str, loja: i64, sequencia: i64, venda: &str, partes: Value) -> Value {
    evento(
        id,
        loja,
        "pagamento_registrado",
        sequencia,
        json!({ "venda": venda, "partes": partes }),
    )
}

async fn abrir_caixa(app: &Application, sessao: &TestResponse) {
    app.post("/caixas")
        .with_cookies_from(sessao)
        .json(&json!({ "aparelho": "A1B2", "valor_inicial_centavos": 10000 }))
        .await
        .assert_redirect_to("/caixa");
}

async fn situacao(loja: i64, uuid: &str) -> laravel::Result<String> {
    let uuid = uuid.to_string();
    Ok(em_loja(loja, async |tx| {
        db::query!(tx, "SELECT situacao FROM vendas WHERE uuid = {uuid}::uuid")
            .scalar::<String>()
            .await
    })
    .await?
    .expect("venda"))
}

/// (forma, valor, recebido, troco, tipo do cartão, bandeira) das partes pagas da venda.
type ParteGravada = (String, i64, Option<i64>, i64, Option<String>, Option<String>);

async fn pagamentos(loja: i64, uuid: &str) -> laravel::Result<Vec<ParteGravada>> {
    let uuid = uuid.to_string();
    em_loja(loja, async |tx| {
        let linhas = db::query!(
            tx,
            "SELECT p.forma, p.valor_centavos, p.recebido_centavos, p.troco_centavos, p.cartao_tipo, p.bandeira
             FROM pagamentos p JOIN vendas v ON v.id = p.venda_id
             WHERE v.uuid = {uuid}::uuid ORDER BY p.id"
        )
        .select()
        .await?;
        linhas
            .iter()
            .map(|linha| {
                Ok((
                    linha.try_get("forma")?,
                    linha.try_get("valor_centavos")?,
                    linha.try_get("recebido_centavos")?,
                    linha.try_get("troco_centavos")?,
                    linha.try_get("cartao_tipo")?,
                    linha.try_get("bandeira")?,
                ))
            })
            .collect()
    })
    .await
}

const VENDA: &str = "0195f4a0-0000-7000-8000-000000000101";
const P1: &str = "0195f4a0-0000-7000-8000-000000000201";
const P2: &str = "0195f4a0-0000-7000-8000-000000000202";
const P3: &str = "0195f4a0-0000-7000-8000-000000000203";

// CA1: pagamento misto que soma exatamente o total fecha a venda; diferente não fecha.
#[laravel::test]
async fn misto_que_soma_o_total_fecha_e_diferente_nao(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    abrir_caixa(&app, &vendedor).await;
    let total = vender(&app, &vendedor, ze, VENDA, 1).await;

    // Passa do total: não grava nada.
    let passou = enviar(
        &app,
        &vendedor,
        vec![pagar(
            P1,
            ze,
            2,
            VENDA,
            json!([
                { "forma": "dinheiro", "valor_centavos": 1000 },
                { "forma": "cartao", "valor_centavos": total, "cartao_tipo": "debito", "bandeira": "Visa" },
            ]),
        )],
    )
    .await;
    assert_eq!(passou[0]["estado"], "rejeitado");
    assert!(
        passou[0]["motivo"].as_str().unwrap().contains("passa do total"),
        "{passou:?}"
    );
    assert!(pagamentos(ze, VENDA).await?.is_empty());
    assert_eq!(situacao(ze, VENDA).await?, "pendente");

    // Soma exata: a venda fica paga, com as duas partes.
    let exato = enviar(
        &app,
        &vendedor,
        vec![pagar(
            P2,
            ze,
            3,
            VENDA,
            json!([
                { "forma": "dinheiro", "valor_centavos": 1000 },
                { "forma": "cartao", "valor_centavos": total - 1000, "cartao_tipo": "debito", "bandeira": "Visa" },
            ]),
        )],
    )
    .await;
    assert_eq!(exato[0]["estado"], "confirmado", "{exato:?}");
    assert_eq!(situacao(ze, VENDA).await?, "paga");
    assert_eq!(pagamentos(ze, VENDA).await?.len(), 2);

    // Venda paga não recebe de novo; o reenvio do mesmo evento não duplica.
    let de_novo = enviar(
        &app,
        &vendedor,
        vec![
            pagar(
                P3,
                ze,
                4,
                VENDA,
                json!([{ "forma": "dinheiro", "valor_centavos": 100 }]),
            ),
            pagar(P2, ze, 3, VENDA, json!([])),
        ],
    )
    .await;
    assert_eq!(de_novo[0]["estado"], "confirmado");
    assert_eq!(de_novo[1]["estado"], "rejeitado");
    assert!(
        de_novo[1]["motivo"].as_str().unwrap().contains("já está paga"),
        "{de_novo:?}"
    );
    assert_eq!(pagamentos(ze, VENDA).await?.len(), 2);

    Ok(())
}

// CA2 e CA3: cartão manual registra crédito ou débito e a bandeira; dinheiro acima do total
// registra o troco.
#[laravel::test]
async fn cartao_manual_e_troco_ficam_registrados(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    abrir_caixa(&app, &vendedor).await;
    let total = vender(&app, &vendedor, ze, VENDA, 1).await;

    let sem_bandeira = enviar(
        &app,
        &vendedor,
        vec![pagar(
            P1,
            ze,
            2,
            VENDA,
            json!([{ "forma": "cartao", "valor_centavos": 500, "cartao_tipo": "credito", "bandeira": "" }]),
        )],
    )
    .await;
    assert_eq!(sem_bandeira[0]["motivo"], "Informe a bandeira do cartão.");

    let pago = enviar(
        &app,
        &vendedor,
        vec![pagar(
            P2,
            ze,
            3,
            VENDA,
            json!([
                { "forma": "cartao", "valor_centavos": 500, "cartao_tipo": "credito", "bandeira": "Elo" },
                { "forma": "dinheiro", "valor_centavos": total - 500, "recebido_centavos": total - 500 + 1300 },
            ]),
        )],
    )
    .await;
    assert_eq!(pago[0]["estado"], "confirmado", "{pago:?}");
    assert_eq!(
        pagamentos(ze, VENDA).await?,
        [
            (
                "cartao".to_string(),
                500,
                None,
                0,
                Some("credito".to_string()),
                Some("Elo".to_string())
            ),
            ("dinheiro".to_string(), total - 500, Some(total + 800), 1300, None, None),
        ]
    );
    assert_eq!(situacao(ze, VENDA).await?, "paga");

    Ok(())
}

// CA4: pagamento parcial deixa a venda pendente até completar.
#[laravel::test]
async fn pagamento_parcial_deixa_a_venda_pendente_ate_completar(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    abrir_caixa(&app, &vendedor).await;
    let total = vender(&app, &vendedor, ze, VENDA, 1).await;

    let parcial = enviar(
        &app,
        &vendedor,
        vec![pagar(
            P1,
            ze,
            2,
            VENDA,
            json!([{ "forma": "dinheiro", "valor_centavos": 1000 }]),
        )],
    )
    .await;
    assert_eq!(parcial[0]["estado"], "confirmado");
    assert_eq!(situacao(ze, VENDA).await?, "pendente");

    // O resto não pode passar do que falta.
    let demais = enviar(
        &app,
        &vendedor,
        vec![pagar(
            P2,
            ze,
            3,
            VENDA,
            json!([{ "forma": "cartao", "valor_centavos": total, "cartao_tipo": "debito", "bandeira": "Visa" }]),
        )],
    )
    .await;
    assert_eq!(demais[0]["estado"], "rejeitado");
    assert_eq!(situacao(ze, VENDA).await?, "pendente");

    let resto = enviar(
        &app,
        &vendedor,
        vec![pagar(
            P3,
            ze,
            4,
            VENDA,
            json!([{ "forma": "cartao", "valor_centavos": total - 1000, "cartao_tipo": "debito", "bandeira": "Visa" }]),
        )],
    )
    .await;
    assert_eq!(resto[0]["estado"], "confirmado");
    assert_eq!(situacao(ze, VENDA).await?, "paga");

    Ok(())
}

// CA5: caixa fechado rejeita recebimento.
#[laravel::test]
async fn caixa_fechado_rejeita_recebimento(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let total = vender(&app, &vendedor, ze, VENDA, 1).await;
    let tudo = json!([{ "forma": "dinheiro", "valor_centavos": total }]);

    let sem_caixa = enviar(&app, &vendedor, vec![pagar(P1, ze, 2, VENDA, tudo.clone())]).await;
    assert_eq!(sem_caixa[0]["estado"], "rejeitado");
    assert!(sem_caixa[0]["motivo"].as_str().unwrap().starts_with("Caixa fechado"));

    abrir_caixa(&app, &vendedor).await;
    em_loja(ze, async |tx| {
        db::query!(tx, "UPDATE caixas SET fechado_em = now(), updated_at = now()")
            .update()
            .await
    })
    .await?;
    let fechado = enviar(&app, &vendedor, vec![pagar(P2, ze, 3, VENDA, tudo)]).await;
    assert_eq!(fechado[0]["estado"], "rejeitado");
    assert!(fechado[0]["motivo"].as_str().unwrap().starts_with("Caixa fechado"));
    assert!(pagamentos(ze, VENDA).await?.is_empty());
    assert_eq!(situacao(ze, VENDA).await?, "pendente");

    Ok(())
}

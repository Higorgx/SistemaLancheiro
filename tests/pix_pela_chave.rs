// H102: confirmar o Pix pela chave e conferir no fechamento (RF-10 CA8 a CA10, RNF-04, RNF-08).

mod comum;

use app::seeders::SENHA_DEMONSTRACAO;
use app::tenant::{em_loja, na_plataforma};
use laravel::db;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const VENDA: &str = "7a1b2c3d-0000-4000-8000-000000000001";

async fn entrar(app: &Application, email: &str) -> TestResponse {
    app.post("/login")
        .form([("email", email), ("password", SENHA_DEMONSTRACAO)])
        .await
}

async fn loja_do_ze() -> laravel::Result<i64> {
    Ok(na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM lojas WHERE nome = 'Lancheria do Zé'")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("loja"))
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

/// Abre o caixa A1B2 com R$ 100,00 e confirma uma venda de um refrigerante; devolve (caixa, total).
async fn caixa_com_venda(app: &Application, sessao: &TestResponse, loja: i64) -> laravel::Result<(i64, i64)> {
    app.post("/caixas")
        .with_cookies_from(sessao)
        .json(&json!({ "aparelho": "A1B2", "valor_inicial_centavos": 10000 }))
        .await
        .assert_redirect_to("/caixa");
    let catalogo = app.get("/sync/catalogo").with_cookies_from(sessao).await.json();
    let refri = catalogo["produtos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|produto| produto["nome"] == "Refrigerante lata")
        .unwrap()
        .clone();
    let total = refri["preco_centavos"].as_i64().unwrap();
    let resultado = enviar(
        app,
        sessao,
        vec![evento(
            VENDA,
            loja,
            "venda_criada",
            1,
            json!({
                "numero": "A1B2-0001",
                "catalogo_versao": catalogo["versao"],
                "total_centavos": total,
                "itens": [{ "produto_id": refri["id"], "quantidade": 1, "preco_centavos": total }],
            }),
        )],
    )
    .await;
    assert_eq!(resultado[0]["estado"], "confirmado", "{resultado:?}");
    let caixa = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT id FROM caixas WHERE aparelho = 'A1B2' AND fechado_em IS NULL"
        )
        .scalar::<i64>()
        .await
    })
    .await?
    .expect("caixa");
    Ok((caixa, total))
}

fn pix(id: &str, loja: i64, sequencia: i64, valor: i64, confirmado: bool) -> Value {
    evento(
        id,
        loja,
        "pagamento_registrado",
        sequencia,
        json!({ "venda": VENDA, "partes": [{ "forma": "pix_chave", "valor_centavos": valor, "confirmado": confirmado }] }),
    )
}

async fn situacao(loja: i64) -> laravel::Result<String> {
    Ok(em_loja(loja, async |tx| {
        db::query!(tx, "SELECT situacao FROM vendas WHERE uuid = {VENDA}::uuid")
            .scalar::<String>()
            .await
    })
    .await?
    .expect("venda"))
}

/// (usuário, motivo, com horário) das confirmações de Pix na auditoria.
async fn confirmacoes(loja: i64) -> laravel::Result<Vec<(i64, String, bool)>> {
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT usuario_id, motivo, created_at IS NOT NULL FROM auditorias WHERE acao = 'pix_confirmado'"
        )
        .select_as::<(i64, String, bool)>()
        .await
    })
    .await
}

async fn id_do(email: &str) -> laravel::Result<i64> {
    let email = email.to_string();
    Ok(na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM users WHERE email = {email}")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("usuário"))
}

// CA2: confirmar na hora grava quem e quando na auditoria e quita a venda.
#[laravel::test]
async fn pix_confirmado_na_hora_vai_para_a_auditoria_e_quita(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = loja_do_ze().await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let (_, total) = caixa_com_venda(&app, &vendedor, loja).await?;

    let resultado = enviar(
        &app,
        &vendedor,
        vec![pix("7a1b2c3d-0000-4000-8000-0000000000a1", loja, 2, total, true)],
    )
    .await;
    assert_eq!(resultado[0]["estado"], "confirmado", "{resultado:?}");
    assert_eq!(situacao(loja).await?, "paga");
    let vendedor_id = id_do("vendedor@lancheriadoze.test").await?;
    let linhas = confirmacoes(loja).await?;
    assert_eq!(linhas.len(), 1);
    assert_eq!(linhas[0].0, vendedor_id);
    assert!(linhas[0].1.contains("A1B2-0001"), "{linhas:?}");
    assert!(linhas[0].2);
    let (por, quando) = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT pix_confirmado_por, pix_confirmado_em IS NOT NULL FROM pagamentos WHERE forma = 'pix_chave'"
        )
        .select_as::<(Option<i64>, bool)>()
        .await
    })
    .await?[0];
    assert_eq!((por, quando), (Some(vendedor_id), true));
    Ok(())
}

// CA2 e CA3: sem confirmação a venda fica pendente e aparece no caixa; a confirmação depois, pela fila,
// quita uma vez só.
#[laravel::test]
async fn pix_nao_confirmado_fica_pendente_e_confirma_pela_fila_sem_duplicar(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = loja_do_ze().await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let (_, total) = caixa_com_venda(&app, &vendedor, loja).await?;

    let resultado = enviar(
        &app,
        &vendedor,
        vec![pix("7a1b2c3d-0000-4000-8000-0000000000b1", loja, 2, total, false)],
    )
    .await;
    assert_eq!(resultado[0]["estado"], "confirmado", "{resultado:?}");
    assert_eq!(situacao(loja).await?, "pendente");
    assert!(confirmacoes(loja).await?.is_empty());
    app.get("/caixa")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .equals("registrados.0.pix_chave.registrado", 0)
        .equals("registrados.0.pix_chave.teve_pix", true)
        .has_count("registrados.0.pix_chave.a_confirmar", 1)
        .equals("registrados.0.pix_chave.a_confirmar.0.numero", "A1B2-0001")
        .equals("registrados.0.pix_chave.a_confirmar.0.valor_centavos", total);
    // Outro pagamento não passa do total: o Pix pendente já cobre a venda.
    let outro = enviar(
        &app,
        &vendedor,
        vec![evento(
            "7a1b2c3d-0000-4000-8000-0000000000b2",
            loja,
            "pagamento_registrado",
            3,
            json!({ "venda": VENDA, "partes": [{ "forma": "dinheiro", "valor_centavos": total }] }),
        )],
    )
    .await;
    assert_eq!(outro[0]["estado"], "rejeitado");

    let confirmar = evento(
        "7a1b2c3d-0000-4000-8000-0000000000b3",
        loja,
        "pix_confirmado",
        4,
        json!({ "venda": VENDA }),
    );
    let primeiro = enviar(&app, &vendedor, vec![confirmar.clone()]).await;
    assert_eq!(primeiro[0]["estado"], "confirmado", "{primeiro:?}");
    assert_eq!(situacao(loja).await?, "paga");
    // Reenvio do mesmo evento e segundo evento para o mesmo Pix: nenhuma confirmação a mais.
    let de_novo = enviar(&app, &vendedor, vec![confirmar]).await;
    assert_eq!(de_novo[0]["estado"], "confirmado");
    let segundo = enviar(
        &app,
        &vendedor,
        vec![evento(
            "7a1b2c3d-0000-4000-8000-0000000000b4",
            loja,
            "pix_confirmado",
            5,
            json!({ "venda": VENDA }),
        )],
    )
    .await;
    assert_eq!(segundo[0]["estado"], "rejeitado");
    assert!(
        segundo[0]["motivo"]
            .as_str()
            .unwrap()
            .contains("Não há Pix a confirmar"),
        "{segundo:?}"
    );
    assert_eq!(confirmacoes(loja).await?.len(), 1);
    app.get("/caixa")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .equals("registrados.0.pix_chave.registrado", total)
        .has_count("registrados.0.pix_chave.a_confirmar", 0);
    Ok(())
}

// CA4: no fechamento, o Pix pela chave é forma própria, com registrado (o confirmado) e conferido.
#[laravel::test]
async fn fechamento_confere_o_pix_pela_chave_como_forma_propria(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = loja_do_ze().await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let (caixa, total) = caixa_com_venda(&app, &vendedor, loja).await?;
    enviar(
        &app,
        &vendedor,
        vec![pix("7a1b2c3d-0000-4000-8000-0000000000c1", loja, 2, total, true)],
    )
    .await;
    let fechamento = |pix: Option<i64>| {
        json!({
            "dinheiro_conferido_centavos": 10000,
            "cartao_conferido_centavos": 0,
            "pix_chave_conferido_centavos": pix,
            "pendentes": 0,
        })
    };

    app.post(&format!("/caixas/{caixa}/fechamento"))
        .with_cookies_from(&vendedor)
        .json(&fechamento(None))
        .await
        .assert_invalid_messages(&[(
            "pix_chave_conferido_centavos",
            "Confira o Pix pela chave no extrato do banco antes de fechar.",
        )]);
    app.post(&format!("/caixas/{caixa}/fechamento"))
        .with_cookies_from(&vendedor)
        .json(&fechamento(Some(total - 100)))
        .await
        .assert_redirect_to("/caixa");

    let conferencias = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT forma, registrado_centavos, conferido_centavos, diferenca_centavos FROM conferencias_do_caixa
             WHERE caixa_id = {caixa} ORDER BY forma"
        )
        .select_as::<(String, i64, i64, i64)>()
        .await
    })
    .await?;
    assert_eq!(
        conferencias,
        [
            ("cartao".to_string(), 0, 0, 0),
            ("dinheiro".to_string(), 10000, 10000, 0),
            ("pix_chave".to_string(), total, total - 100, -100),
        ]
    );
    Ok(())
}

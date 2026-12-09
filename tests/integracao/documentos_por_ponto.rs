// H42: documentos ativos por ponto (RF-06 CA2, RF-18 CA1 e CA2). Cada documento do caixa e do balcão
// liga e desliga sozinho; só o documento ativo entra na fila de impressão.

use app::seeders::SENHA_DEMONSTRACAO;
use app::tenant::{em_loja, na_plataforma};
use laravel::db;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const VENDA: &str = "7a1b2c3d-0000-4000-8000-000000000042";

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

async fn ativar(app: &Application, sessao: &TestResponse, documentos: &[&str]) -> TestResponse {
    app.put("/documentos-ativos")
        .with_cookies_from(sessao)
        .json(&json!({ "documentos": documentos }))
        .await
}

async fn ativos(loja: i64) -> laravel::Result<Vec<String>> {
    em_loja(loja, async |tx| {
        Ok(
            db::query!(tx, "SELECT documento FROM documentos_ativos ORDER BY documento")
                .select_as::<(String,)>()
                .await?
                .into_iter()
                .map(|(documento,)| documento)
                .collect(),
        )
    })
    .await
}

/// (tipo, conteúdo) da fila de impressão. O id é UUID e o horário vem do aparelho: a ordem não diz o
/// que entrou depois, por isso `entraram` compara com a foto anterior.
async fn fila(loja: i64) -> laravel::Result<Vec<(String, String)>> {
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT tipo, conteudo FROM documentos_impressao ORDER BY tipo, conteudo"
        )
        .select_as::<(String, String)>()
        .await
    })
    .await
}

/// O que está na fila agora e não estava na foto `antes`.
async fn entraram(loja: i64, antes: &[(String, String)]) -> laravel::Result<Vec<(String, String)>> {
    let mut restantes = antes.to_vec();
    let mut novos = Vec::new();
    for documento in fila(loja).await? {
        match restantes.iter().position(|outro| *outro == documento) {
            Some(posicao) => {
                restantes.remove(posicao);
            }
            None => novos.push(documento),
        }
    }
    Ok(novos)
}

fn movimento(id: &str, loja: i64, sequencia: i64, tipo: &str, valor: i64) -> Value {
    evento(
        id,
        loja,
        "movimento_caixa",
        sequencia,
        json!({ "tipo": tipo, "valor_centavos": valor, "motivo": "Teste" }),
    )
}

// CA1 e CA2 (parcial, C-010): os sete documentos já gerados ligam e desligam um a um; o cupom fiscal
// ainda não é gerado e não liga, com a etapa em que chega; documento fora da lista é recusado; só
// quem cuida das impressoras altera.
#[laravel::test]
async fn cada_documento_liga_e_desliga_sozinho(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = loja_do_ze().await?;
    let ze = entrar(&app, "proprietario@lancheriadoze.test").await;

    for (futuro, quando) in [("cupom_fiscal", "Chega na Fase 13, com a nota fiscal (NFC-e).")] {
        ativar(&app, &ze, &["sangria", futuro])
            .await
            .assert_invalid_messages(&[(
                "documentos",
                format!("Este documento ainda não é impresso. {quando}").as_str(),
            )]);
        app.get("/impressoras")
            .with_cookies_from(&ze)
            .await
            .assert_inertia()
            .equals(&format!("documentos_futuros.{futuro}"), quando);
    }
    assert_eq!(ativos(loja).await?, Vec::<String>::new(), "a recusa não grava nada");

    let todos = [
        "pagamento",
        "fechamento",
        "sangria",
        "suprimento",
        "ficha",
        "retirada",
        "pre_conta",
    ];
    ativar(&app, &ze, &todos).await.assert_redirect_to("/impressoras");
    let mut esperado: Vec<String> = todos.iter().map(|documento| documento.to_string()).collect();
    esperado.sort();
    assert_eq!(ativos(loja).await?, esperado);

    ativar(&app, &ze, &["sangria", "ficha"])
        .await
        .assert_redirect_to("/impressoras");
    assert_eq!(ativos(loja).await?, vec!["ficha", "sangria"]);
    app.get("/impressoras")
        .with_cookies_from(&ze)
        .await
        .assert_inertia()
        .component("Impressoras/Index")
        .equals("documentos_ativos", json!(["ficha", "sangria"]));

    ativar(&app, &ze, &["comanda_cozinha"])
        .await
        .assert_invalid_messages(&[("documentos", "Documento desconhecido.")]);
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    ativar(&app, &vendedor, &[]).await.assert_forbidden();
    assert_eq!(ativos(loja).await?, vec!["ficha", "sangria"]);
    Ok(())
}

// CA3: o documento só é gerado quando está ativo no ponto dele. Sangria ativa e suprimento desligado;
// depois pagamento e fechamento, primeiro desligados e então ligados.
#[laravel::test]
async fn so_o_documento_ativo_vai_para_a_fila(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = loja_do_ze().await?;
    let ze = entrar(&app, "proprietario@lancheriadoze.test").await;
    ativar(&app, &ze, &["sangria"]).await.assert_redirect_to("/impressoras");
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let (caixa, total) = caixa_com_venda(&app, &vendedor, loja).await?;
    let antes = fila(loja).await?;

    let resultado = enviar(
        &app,
        &vendedor,
        vec![
            movimento("7a1b2c3d-0000-4000-8000-0000000000a1", loja, 2, "sangria", 5000),
            movimento("7a1b2c3d-0000-4000-8000-0000000000a2", loja, 3, "suprimento", 2000),
            evento(
                "7a1b2c3d-0000-4000-8000-0000000000a3",
                loja,
                "pagamento_registrado",
                4,
                json!({ "venda": VENDA, "partes": [{ "forma": "dinheiro", "valor_centavos": total, "recebido_centavos": total + 300 }] }),
            ),
        ],
    )
    .await;
    assert!(
        resultado.iter().all(|item| item["estado"] == "confirmado"),
        "{resultado:?}"
    );
    let novos = entraram(loja, &antes).await?;
    assert_eq!(novos.len(), 1, "{novos:?}");
    assert_eq!(novos[0].0, "sangria");
    assert!(
        novos[0].1.contains("SANGRIA") && novos[0].1.contains("R$ 50,00"),
        "{}",
        novos[0].1
    );

    ativar(&app, &ze, &["pagamento", "fechamento"])
        .await
        .assert_redirect_to("/impressoras");
    let antes = fila(loja).await?;
    let resultado = enviar(
        &app,
        &vendedor,
        vec![movimento(
            "7a1b2c3d-0000-4000-8000-0000000000a4",
            loja,
            5,
            "sangria",
            1000,
        )],
    )
    .await;
    assert_eq!(resultado[0]["estado"], "confirmado", "{resultado:?}");
    assert_eq!(
        entraram(loja, &antes).await?,
        vec![],
        "sangria desligada não gera documento"
    );

    app.post(&format!("/caixas/{caixa}/fechamento"))
        .with_cookies_from(&vendedor)
        .json(&json!({
            "dinheiro_conferido_centavos": 10000 - 5000 + 2000 - 1000 + total,
            "cartao_conferido_centavos": 0,
            "pendentes": 0,
        }))
        .await
        .assert_redirect_to("/caixa");
    let novos = entraram(loja, &antes).await?;
    assert_eq!(novos.len(), 1, "{novos:?}");
    assert_eq!(novos[0].0, "fechamento");
    assert!(
        novos[0].1.starts_with(&format!("FECHAMENTO - caixa {caixa}")),
        "{}",
        novos[0].1
    );
    Ok(())
}

// CA3: com o pagamento ativo, o comprovante sai com o pedido, a forma e o troco.
#[laravel::test]
async fn pagamento_ativo_gera_o_comprovante(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = loja_do_ze().await?;
    let ze = entrar(&app, "proprietario@lancheriadoze.test").await;
    ativar(&app, &ze, &["pagamento"])
        .await
        .assert_redirect_to("/impressoras");
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let (_, total) = caixa_com_venda(&app, &vendedor, loja).await?;
    let antes = fila(loja).await?;
    assert!(
        antes.iter().all(|(tipo, _)| tipo != "ficha"),
        "ficha desligada não sai com a venda: {antes:?}"
    );

    let resultado = enviar(
        &app,
        &vendedor,
        vec![evento(
            "7a1b2c3d-0000-4000-8000-0000000000b1",
            loja,
            "pagamento_registrado",
            2,
            json!({ "venda": VENDA, "partes": [{ "forma": "dinheiro", "valor_centavos": total, "recebido_centavos": total + 300 }] }),
        )],
    )
    .await;
    assert_eq!(resultado[0]["estado"], "confirmado", "{resultado:?}");
    let novos = entraram(loja, &antes).await?;
    assert_eq!(novos.len(), 1, "{novos:?}");
    assert_eq!(novos[0].0, "pagamento");
    assert!(
        novos[0].1.starts_with("PAGAMENTO - Pedido A1B2-0001") && novos[0].1.contains("Troco: R$ 3,00"),
        "{}",
        novos[0].1
    );
    Ok(())
}

// CA2 e CA3: com a ficha do balcão ativa, a venda confirmada gera a ficha com o número e os itens.
#[laravel::test]
async fn ficha_ativa_sai_com_a_venda(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = loja_do_ze().await?;
    let ze = entrar(&app, "proprietario@lancheriadoze.test").await;
    ativar(&app, &ze, &["ficha"]).await.assert_redirect_to("/impressoras");
    let antes = fila(loja).await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    caixa_com_venda(&app, &vendedor, loja).await?;
    let fichas: Vec<_> = entraram(loja, &antes)
        .await?
        .into_iter()
        .filter(|(tipo, _)| tipo == "ficha")
        .collect();
    assert_eq!(
        fichas,
        vec![(
            "ficha".to_string(),
            "FICHA - Pedido A1B2-0001\n1x Refrigerante lata".to_string()
        )]
    );
    Ok(())
}

// C-010 (RF-23 CA2): o pedido para retirada gera a senha de retirada só com o documento ativo.
#[laravel::test]
async fn retirada_ativa_sai_com_o_pedido_para_retirada(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = loja_do_ze().await?;
    let ze = entrar(&app, "proprietario@lancheriadoze.test").await;
    ativar(&app, &ze, &["retirada"])
        .await
        .assert_redirect_to("/impressoras");
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let (_, total) = caixa_com_venda(&app, &vendedor, loja).await?;
    let antes = fila(loja).await?;
    assert!(
        antes.iter().all(|(tipo, _)| tipo != "retirada"),
        "balcão sem retirada não gera"
    );

    let catalogo = app.get("/sync/catalogo").with_cookies_from(&vendedor).await.json();
    let refri = catalogo["produtos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|produto| produto["nome"] == "Refrigerante lata")
        .unwrap()
        .clone();
    let resultado = enviar(
        &app,
        &vendedor,
        vec![evento(
            "7a1b2c3d-0000-4000-8000-0000000000b1",
            loja,
            "venda_criada",
            2,
            json!({
                "numero": "A1B2-0002", "catalogo_versao": catalogo["versao"], "total_centavos": total,
                "tipo_de_entrega": "retirada",
                "itens": [{ "produto_id": refri["id"], "quantidade": 1, "preco_centavos": total }],
            }),
        )],
    )
    .await;
    assert_eq!(resultado[0]["estado"], "confirmado", "{resultado:?}");
    let retiradas: Vec<_> = entraram(loja, &antes)
        .await?
        .into_iter()
        .filter(|(tipo, _)| tipo == "retirada")
        .collect();
    assert_eq!(retiradas.len(), 1);
    assert!(
        retiradas[0]
            .1
            .starts_with("RETIRADA - Pedido A1B2-0002\n1x Refrigerante lata\nTotal: "),
        "{}",
        retiradas[0].1
    );
    Ok(())
}

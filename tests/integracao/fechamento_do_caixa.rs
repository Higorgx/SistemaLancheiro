// H39: fechar caixa com conferência e diferença (RF-09 CA4 e CA5, RNF-08, UC-03). O cálculo tem
// teste de unidade em src/caixa.rs.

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

async fn usuario(email: &str) -> laravel::Result<i64> {
    let email = email.to_string();
    Ok(na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM users WHERE email = {email}")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("usuário"))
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

fn evento(id: u32, loja: i64, tipo: &str, dados: Value) -> Value {
    json!({
        "id": format!("0195f4a0-0000-7000-8000-{id:012}"),
        "loja": loja,
        "tipo": tipo,
        "aparelho": "A1B2",
        "sequencia": id,
        "criado_em": "2026-12-08T22:00:00-03:00",
        "dados": dados,
    })
}

/// Abre o caixa com R$ 100,00, faz suprimento de 20,00, sangria de 50,00 e uma venda paga com
/// cartão e dinheiro (com troco). Devolve o caixa, o recebido em dinheiro e o recebido em cartão.
async fn movimentar_o_dia(app: &Application, sessao: &TestResponse, loja: i64) -> laravel::Result<(i64, i64, i64)> {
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
    let preco = refri["preco_centavos"].as_i64().unwrap();
    let total = 3 * preco;
    let venda = "0195f4a0-0000-7000-8000-000000000005";
    let resultados = enviar(
        app,
        sessao,
        vec![
            evento(
                1,
                loja,
                "movimento_caixa",
                json!({ "tipo": "suprimento", "valor_centavos": 2000, "motivo": "Troco" }),
            ),
            evento(
                2,
                loja,
                "movimento_caixa",
                json!({ "tipo": "sangria", "valor_centavos": 5000, "motivo": "Depósito" }),
            ),
            json!({
                "id": venda,
                "loja": loja,
                "tipo": "venda_criada",
                "aparelho": "A1B2",
                "sequencia": 3,
                "criado_em": "2026-12-08T22:00:00-03:00",
                "dados": {
                    "numero": "A1B2-0003",
                    "catalogo_versao": catalogo["versao"],
                    "total_centavos": total,
                    "itens": [{ "produto_id": refri["id"], "quantidade": 3, "preco_centavos": preco }],
                },
            }),
            evento(
                4,
                loja,
                "pagamento_registrado",
                json!({ "venda": venda, "partes": [
                { "forma": "cartao", "valor_centavos": preco, "cartao_tipo": "debito", "bandeira": "Visa" },
                { "forma": "dinheiro", "valor_centavos": total - preco, "recebido_centavos": total - preco + 600 },
            ] }),
            ),
        ],
    )
    .await;
    assert!(
        resultados.iter().all(|resultado| resultado["estado"] == "confirmado"),
        "{resultados:?}"
    );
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
    Ok((caixa, total - preco, preco))
}

async fn fechar(app: &Application, sessao: &TestResponse, caixa: i64, dados: Value) -> TestResponse {
    app.post(&format!("/caixas/{caixa}/fechamento"))
        .with_cookies_from(sessao)
        .json(&dados)
        .await
}

// CA1: o fechamento mostra o valor registrado de cada forma.
#[laravel::test]
async fn fechamento_mostra_o_valor_registrado_por_forma(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let (caixa, em_dinheiro, em_cartao) = movimentar_o_dia(&app, &vendedor, ze).await?;

    // Dinheiro: 100,00 inicial + 20,00 de suprimento - 50,00 de sangria + o recebido (o troco não fica).
    app.get("/caixa")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .has_count("registrados", 1)
        .equals("registrados.0.caixa_id", caixa)
        .equals("registrados.0.dinheiro", 10000 + 2000 - 5000 + em_dinheiro)
        .equals("registrados.0.cartao", em_cartao);

    Ok(())
}

// CA2: a diferença, positiva ou negativa, fica registrada por forma, com quem fechou.
#[laravel::test]
async fn diferenca_fica_registrada_por_forma(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let bruno = usuario("vendedor@lancheriadoze.test").await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let (caixa, em_dinheiro, em_cartao) = movimentar_o_dia(&app, &vendedor, ze).await?;
    let dinheiro = 7000 + em_dinheiro;

    fechar(
        &app,
        &vendedor,
        caixa,
        json!({
            "dinheiro_conferido_centavos": dinheiro - 300,
            "cartao_conferido_centavos": em_cartao + 50,
            "pendentes": 0,
            "justificativa": "Troco dado a mais",
        }),
    )
    .await
    .assert_redirect_to("/caixa");

    let (conferencias, fechado) = em_loja(ze, async |tx| {
        let linhas = db::query!(
            tx,
            "SELECT forma, registrado_centavos, conferido_centavos, diferenca_centavos
             FROM conferencias_do_caixa WHERE caixa_id = {caixa} ORDER BY forma DESC"
        )
        .select()
        .await?;
        let conferencias = linhas
            .iter()
            .map(|linha| {
                Ok((
                    linha.try_get::<String>("forma")?,
                    linha.try_get::<i64>("registrado_centavos")?,
                    linha.try_get::<i64>("conferido_centavos")?,
                    linha.try_get::<i64>("diferenca_centavos")?,
                ))
            })
            .collect::<laravel::Result<Vec<_>>>()?;
        let fechado = db::query!(
            tx,
            "SELECT fechado_em IS NOT NULL AS fechado, fechado_por, justificativa FROM caixas WHERE id = {caixa}"
        )
        .select()
        .await?;
        let linha = &fechado[0];
        Ok((
            conferencias,
            (
                linha.try_get::<bool>("fechado")?,
                linha.try_get::<i64>("fechado_por")?,
                linha.try_get::<String>("justificativa")?,
            ),
        ))
    })
    .await?;
    assert_eq!(
        conferencias,
        [
            ("dinheiro".to_string(), dinheiro, dinheiro - 300, -300),
            ("cartao".to_string(), em_cartao, em_cartao + 50, 50),
        ]
    );
    assert_eq!(fechado, (true, bruno, "Troco dado a mais".to_string()));
    app.get("/caixa")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .has_count("caixas", 0);

    // Fechado, não fecha de novo.
    fechar(
        &app,
        &vendedor,
        caixa,
        json!({ "dinheiro_conferido_centavos": 0, "cartao_conferido_centavos": 0, "pendentes": 0 }),
    )
    .await
    .assert_not_found();

    Ok(())
}

// CA3: conferência incompleta ou fila do aparelho com eventos impedem o fechamento; o caixa de outra
// loja não é encontrado.
#[laravel::test]
async fn conferencia_incompleta_ou_fila_cheia_impedem_fechar(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let (caixa, _, _) = movimentar_o_dia(&app, &vendedor, ze).await?;

    fechar(
        &app,
        &vendedor,
        caixa,
        json!({ "dinheiro_conferido_centavos": 1000, "pendentes": 0 }),
    )
    .await
    .assert_invalid(&["cartao_conferido_centavos"]);
    fechar(
        &app,
        &vendedor,
        caixa,
        json!({ "cartao_conferido_centavos": 1000, "pendentes": 0 }),
    )
    .await
    .assert_invalid(&["dinheiro_conferido_centavos"]);
    fechar(
        &app,
        &vendedor,
        caixa,
        json!({ "dinheiro_conferido_centavos": 1000, "cartao_conferido_centavos": 1000, "pendentes": 1 }),
    )
    .await
    .assert_invalid(&["pendentes"]);

    let gerente_centro = entrar(&app, "gerente@hamburgueriacentro.test").await;
    fechar(
        &app,
        &gerente_centro,
        caixa,
        json!({ "dinheiro_conferido_centavos": 0, "cartao_conferido_centavos": 0, "pendentes": 0 }),
    )
    .await
    .assert_not_found();

    let ainda_aberto = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "SELECT count(*)::bigint FROM caixas WHERE id = {caixa} AND fechado_em IS NULL"
        )
        .scalar::<i64>()
        .await
    })
    .await?;
    assert_eq!(ainda_aberto, Some(1));
    let conferencias = em_loja(ze, async |tx| {
        db::query!(tx, "SELECT count(*)::bigint FROM conferencias_do_caixa")
            .scalar::<i64>()
            .await
    })
    .await?;
    assert_eq!(conferencias, Some(0));

    Ok(())
}

// H88 (RF-21 CA2): o relatório mostra, em cada fechamento, sistema, conferido e diferença por
// forma; o Vendedor vê só os caixas dele.
#[laravel::test]
async fn relatorio_de_caixa_mostra_conferencia_e_diferenca(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let (caixa, em_dinheiro, em_cartao) = movimentar_o_dia(&app, &vendedor, ze).await?;
    let dinheiro = 7000 + em_dinheiro;
    fechar(
        &app,
        &vendedor,
        caixa,
        json!({
            "dinheiro_conferido_centavos": dinheiro - 300,
            "cartao_conferido_centavos": em_cartao,
            "pendentes": 0,
            "justificativa": "Troco dado a mais",
        }),
    )
    .await
    .assert_redirect_to("/caixa");
    let gerente = usuario("gerente@lancheriadoze.test").await?;
    em_loja(ze, async |tx| {
        db::query!(
            tx,
            "INSERT INTO caixas (tenant_id, usuario_id, aparelho, valor_inicial_centavos, aberto_em, fechado_em,
                                 fechado_por, created_at, updated_at)
             VALUES ({ze}, {gerente}, 'C3D4', 0, now() - interval '2 hours', now() - interval '1 hour', {gerente},
                     now(), now())"
        )
        .insert()
        .await
    })
    .await?;

    let sessao_do_gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    let pagina = app
        .get("/relatorios/caixa")
        .with_cookies_from(&sessao_do_gerente)
        .await
        .assert_inertia();
    pagina
        .component("Relatorios/Caixa")
        .has_count("fechamentos", 2)
        .equals("fechamentos.0.aparelho", "A1B2")
        .equals("fechamentos.0.justificativa", "Troco dado a mais")
        .equals("fechamentos.0.formas.0.forma", "cartao")
        .equals("fechamentos.0.formas.0.diferenca_centavos", 0)
        .equals("fechamentos.0.formas.1.forma", "dinheiro")
        .equals("fechamentos.0.formas.1.registrado_centavos", dinheiro)
        .equals("fechamentos.0.formas.1.conferido_centavos", dinheiro - 300)
        .equals("fechamentos.0.formas.1.diferenca_centavos", -300);

    app.get("/relatorios/caixa")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .equals("so_os_meus", true)
        .has_count("fechamentos", 1)
        .equals("fechamentos.0.aparelho", "A1B2");
    Ok(())
}

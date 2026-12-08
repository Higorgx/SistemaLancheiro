// H55: baixa por ficha técnica e reversão (RF-13 CA1, RF-24 CA4, arquitetura 8.6). A venda aceita
// baixa os insumos do produto, de cada adicional e, no combo, dos produtos que o compõem; cancelamento
// e devolução devolvem a baixa dos itens afetados; venda sem estoque baixa mesmo assim e gera alerta.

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

async fn enviar(
    app: &Application,
    sessao: &TestResponse,
    id: &str,
    loja: i64,
    tipo: &str,
    sequencia: i64,
    dados: Value,
) {
    let resposta = app
        .post("/sync/eventos")
        .with_cookies_from(sessao)
        .json(&json!({ "eventos": [{
            "id": id, "loja": loja, "tipo": tipo, "aparelho": "A1B2", "sequencia": sequencia,
            "criado_em": "2026-12-08T20:00:00-03:00", "dados": dados,
        }] }))
        .await;
    resposta.assert_ok();
    assert_eq!(resposta.json()[0]["estado"], "confirmado", "{:?}", resposta.json());
}

async fn id(loja: i64, tabela: &'static str, nome: &str) -> laravel::Result<i64> {
    let nome = nome.to_string();
    Ok(em_loja(loja, async move |tx| match tabela {
        "produtos" => {
            db::query!(tx, "SELECT id FROM produtos WHERE nome = {nome}")
                .scalar::<i64>()
                .await
        }
        "insumos" => {
            db::query!(tx, "SELECT id FROM insumos WHERE nome = {nome}")
                .scalar::<i64>()
                .await
        }
        _ => {
            db::query!(tx, "SELECT min(id) FROM opcoes WHERE nome = {nome}")
                .scalar::<i64>()
                .await
        }
    })
    .await?
    .expect(tabela))
}

/// Insumos com saldo inicial e fichas: X-Salada (pão e 150 g de carne), Bacon do X-Salada (30 g),
/// X-Burger (pão e 120 g), Batata frita (200 g) e Refrigerante lata (uma lata).
async fn montar_fichas(loja: i64) -> laravel::Result<()> {
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "INSERT INTO insumos (tenant_id, nome, unidade, saldo, created_at, updated_at) VALUES
                ({loja}, 'Pão', 'un', 10, now(), now()), ({loja}, 'Carne', 'kg', 2, now(), now()),
                ({loja}, 'Bacon', 'kg', 0.5, now(), now()), ({loja}, 'Batata', 'kg', 1, now(), now()),
                ({loja}, 'Lata', 'un', 1, now(), now())"
        )
        .insert()
        .await?;
        db::query!(
            tx,
            "INSERT INTO itens_da_ficha (tenant_id, produto_id, opcao_id, insumo_id, quantidade, created_at, updated_at)
             SELECT {loja}, p.id, NULL, i.id, f.quantidade, now(), now()
             FROM (VALUES ('X-Salada', 'Pão', 1.0), ('X-Salada', 'Carne', 0.150), ('X-Burger', 'Pão', 1.0),
                          ('X-Burger', 'Carne', 0.120), ('Batata frita', 'Batata', 0.200),
                          ('Refrigerante lata', 'Lata', 1.0)) AS f (produto, insumo, quantidade)
             JOIN produtos p ON p.nome = f.produto JOIN insumos i ON i.nome = f.insumo"
        )
        .insert()
        .await?;
        db::query!(
            tx,
            "INSERT INTO itens_da_ficha (tenant_id, produto_id, opcao_id, insumo_id, quantidade, created_at, updated_at)
             SELECT {loja}, NULL, o.id, i.id, 0.030, now(), now()
             FROM opcoes o JOIN grupos_de_opcoes g ON g.id = o.grupo_id JOIN produtos p ON p.id = g.produto_id
             JOIN insumos i ON i.nome = 'Bacon'
             WHERE o.nome = 'Bacon' AND p.nome = 'X-Salada'"
        )
        .insert()
        .await?;
        Ok(())
    })
    .await
}

/// Saldos por insumo, como o banco guarda.
async fn saldos(loja: i64) -> laravel::Result<Vec<(String, String)>> {
    em_loja(loja, async |tx| {
        db::query!(tx, "SELECT nome, saldo::text FROM insumos ORDER BY id")
            .select_as::<(String, String)>()
            .await
    })
    .await
}

fn esperado(lista: &[(&str, &str)]) -> Vec<(String, String)> {
    lista
        .iter()
        .map(|(nome, saldo)| (nome.to_string(), saldo.to_string()))
        .collect()
}

async fn venda_por_numero(loja: i64, numero: &str) -> laravel::Result<i64> {
    let numero = numero.to_string();
    Ok(em_loja(loja, async move |tx| {
        db::query!(tx, "SELECT id FROM vendas WHERE numero = {numero}")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("venda"))
}

async fn corrigir(app: &Application, sessao: &TestResponse, venda: i64, dados: Value) {
    app.post(&format!("/vendas/{venda}/correcoes"))
        .with_cookies_from(sessao)
        .header("referer", format!("/vendas/{venda}"))
        .json(&dados)
        .await
        .assert_redirect_to(&format!("/vendas/{venda}"));
}

#[laravel::test]
async fn venda_baixa_pela_ficha_e_correcao_reverte(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    montar_fichas(ze).await?;
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    let versao = app.get("/sync/catalogo").with_cookies_from(&gerente).await.json()["versao"].clone();
    let (salada, combo) = (
        id(ze, "produtos", "X-Salada").await?,
        id(ze, "produtos", "Combo X-Burger").await?,
    );
    let (ponto, bacon, lata) = (
        id(ze, "opcoes", "Ao ponto").await?,
        id(ze, "opcoes", "Bacon").await?,
        id(ze, "opcoes", "Refrigerante lata").await?,
    );

    // CA1: 2 X-Salada com bacon e 1 combo com refrigerante.
    enviar(
        &app,
        &gerente,
        "0195f4a0-0000-7000-8000-000000550001",
        ze,
        "venda_criada",
        1,
        json!({ "numero": "A1B2-0551", "catalogo_versao": versao, "total_centavos": 10300, "itens": [
            { "produto_id": salada, "quantidade": 2, "preco_centavos": 3200, "opcoes": [ponto, bacon] },
            { "produto_id": combo, "quantidade": 1, "preco_centavos": 3900, "opcoes": [lata] },
        ] }),
    )
    .await;
    assert_eq!(
        saldos(ze).await?,
        esperado(&[
            ("Pão", "7.000"),
            ("Carne", "1.580"),
            ("Bacon", "0.440"),
            ("Batata", "0.800"),
            ("Lata", "0.000"),
        ])
    );
    let venda = venda_por_numero(ze, "A1B2-0551").await?;
    let movimentos = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "SELECT i.nome, m.quantidade::text, m.saldo_anterior::text FROM movimentos_de_estoque m
             JOIN insumos i ON i.id = m.insumo_id
             WHERE m.venda_id = {venda} AND m.tipo = 'venda' ORDER BY m.insumo_id, m.item_da_venda_id"
        )
        .select_as::<(String, String, String)>()
        .await
    })
    .await?;
    assert_eq!(
        movimentos,
        [
            ("Pão", "-2.000", "10.000"),
            ("Pão", "-1.000", "8.000"),
            ("Carne", "-0.300", "2.000"),
            ("Carne", "-0.120", "1.700"),
            ("Bacon", "-0.060", "0.500"),
            ("Batata", "-0.200", "1.000"),
            ("Lata", "-1.000", "1.000"),
        ]
        .map(|(a, b, c)| (a.to_string(), b.to_string(), c.to_string()))
    );

    // CA3: sem lata no estoque, a venda é aceita, o saldo fica negativo e a tela avisa.
    let refri = id(ze, "produtos", "Refrigerante lata").await?;
    enviar(
        &app,
        &gerente,
        "0195f4a0-0000-7000-8000-000000550002",
        ze,
        "venda_criada",
        2,
        json!({ "numero": "A1B2-0552", "catalogo_versao": versao, "total_centavos": 1400, "itens": [
            { "produto_id": refri, "quantidade": 2, "preco_centavos": 700 },
        ] }),
    )
    .await;
    let lata_insumo = id(ze, "insumos", "Lata").await?;
    assert_eq!(saldos(ze).await?[4], ("Lata".to_string(), "-2.000".to_string()));
    app.get("/insumos")
        .with_cookies_from(&gerente)
        .await
        .assert_inertia()
        .has_count("insuficientes", 1)
        .equals("insuficientes.0", lata_insumo);

    // CA2: a devolução de 1 X-Salada devolve pão, carne e bacon de uma unidade.
    app.post("/caixas")
        .with_cookies_from(&gerente)
        .json(&json!({ "aparelho": "A1B2", "valor_inicial_centavos": 10000 }))
        .await
        .assert_redirect_to("/caixa");
    for (n, (uuid, valor)) in [
        ("0195f4a0-0000-7000-8000-000000550001", 10300),
        ("0195f4a0-0000-7000-8000-000000550002", 1400),
    ]
    .into_iter()
    .enumerate()
    {
        enviar(
            &app,
            &gerente,
            &format!("0195f4a0-0000-7000-8000-00000055010{n}"),
            ze,
            "pagamento_registrado",
            10 + n as i64,
            json!({ "venda": uuid, "partes": [{ "forma": "dinheiro", "valor_centavos": valor, "recebido_centavos": valor }] }),
        )
        .await;
    }
    let item_salada = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "SELECT id FROM itens_da_venda WHERE venda_id = {venda} AND produto_id = {salada}"
        )
        .scalar::<i64>()
        .await
    })
    .await?
    .expect("item");
    corrigir(
        &app,
        &gerente,
        venda,
        json!({ "acao": "devolucao", "motivo": "Lanche frio", "itens": [{ "item_id": item_salada, "quantidade": 1 }] }),
    )
    .await;
    assert_eq!(
        saldos(ze).await?,
        esperado(&[
            ("Pão", "8.000"),
            ("Carne", "1.730"),
            ("Bacon", "0.470"),
            ("Batata", "0.800"),
            ("Lata", "-2.000"),
        ])
    );

    // A ficha mudou depois da venda: o cancelamento devolve o que a venda baixou, não a ficha nova.
    em_loja(ze, async |tx| {
        db::query!(
            tx,
            "UPDATE itens_da_ficha SET quantidade = 2 WHERE produto_id = {salada}
             AND insumo_id = (SELECT id FROM insumos WHERE nome = 'Pão')"
        )
        .update()
        .await
    })
    .await?;
    corrigir(
        &app,
        &gerente,
        venda,
        json!({ "acao": "cancelamento", "motivo": "Cliente desistiu" }),
    )
    .await;
    assert_eq!(
        saldos(ze).await?,
        esperado(&[
            ("Pão", "10.000"),
            ("Carne", "2.000"),
            ("Bacon", "0.500"),
            ("Batata", "1.000"),
            ("Lata", "-1.000"),
        ])
    );
    let reversoes = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "SELECT a.acao, count(*) FROM movimentos_de_estoque m JOIN auditorias a ON a.id = m.auditoria_id
             WHERE m.venda_id = {venda} AND m.tipo = 'reversao_de_venda' GROUP BY a.acao ORDER BY a.acao"
        )
        .select_as::<(String, i64)>()
        .await
    })
    .await?;
    assert_eq!(
        reversoes,
        [("cancelamento".to_string(), 7), ("devolucao".to_string(), 3)]
    );

    // Estorno não devolve ao estoque (D-49): o lanche já saiu.
    let segunda = venda_por_numero(ze, "A1B2-0552").await?;
    corrigir(
        &app,
        &gerente,
        segunda,
        json!({ "acao": "estorno", "motivo": "Cobrança em dobro" }),
    )
    .await;
    assert_eq!(saldos(ze).await?[4], ("Lata".to_string(), "-1.000".to_string()));

    // Venda sem ficha técnica não mexe no estoque.
    let pudim = id(ze, "produtos", "Pudim").await?;
    enviar(
        &app,
        &gerente,
        "0195f4a0-0000-7000-8000-000000550003",
        ze,
        "venda_criada",
        3,
        json!({ "numero": "A1B2-0553", "catalogo_versao": versao, "total_centavos": 1000, "itens": [
            { "produto_id": pudim, "quantidade": 1, "preco_centavos": 1000 },
        ] }),
    )
    .await;
    let sem_ficha = venda_por_numero(ze, "A1B2-0553").await?;
    let movimentos = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "SELECT count(*) FROM movimentos_de_estoque WHERE venda_id = {sem_ficha}"
        )
        .scalar::<i64>()
        .await
    })
    .await?;
    assert_eq!(movimentos, Some(0));
    Ok(())
}

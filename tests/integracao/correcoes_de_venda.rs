// H51: cancelar, estornar, devolver e reabrir venda (RF-24, RN-03, UC-09). A correção é rota de
// servidor (exige conexão); o caixa recebe a saída por forma de pagamento e a auditoria guarda o
// estado anterior.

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

async fn enviar(app: &Application, sessao: &TestResponse, eventos: Vec<Value>) -> Vec<Value> {
    let resposta = app
        .post("/sync/eventos")
        .with_cookies_from(sessao)
        .json(&json!({ "eventos": eventos }))
        .await;
    resposta.assert_ok();
    resposta.json().as_array().unwrap().clone()
}

fn evento(id: String, loja: i64, tipo: &str, sequencia: i64, dados: Value) -> Value {
    json!({
        "id": id, "loja": loja, "tipo": tipo, "aparelho": "A1B2", "sequencia": sequencia,
        "criado_em": "2026-12-08T19:00:00-03:00", "dados": dados,
    })
}

/// Venda de três refrigerantes (R$ 21,00) pelo aparelho A1B2; devolve o id da venda.
async fn vender(app: &Application, sessao: &TestResponse, loja: i64, n: i64) -> laravel::Result<(i64, String)> {
    let catalogo: Value = app.get("/sync/catalogo").with_cookies_from(sessao).await.json();
    let refri = catalogo["produtos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|produto| produto["nome"] == "Refrigerante lata")
        .and_then(|produto| produto["id"].as_i64())
        .unwrap();
    let uuid = format!("0195f4a0-0000-7000-8000-0000000051{n:02}");
    let numero = format!("A1B2-{n:04}");
    let resultado = enviar(
        app,
        sessao,
        vec![evento(
            uuid.clone(),
            loja,
            "venda_criada",
            n * 10,
            json!({
                "numero": numero, "catalogo_versao": catalogo["versao"], "total_centavos": 2100,
                "itens": [{ "produto_id": refri, "quantidade": 3, "preco_centavos": 700 }],
            }),
        )],
    )
    .await;
    assert_eq!(resultado[0]["estado"], "confirmado", "{resultado:?}");
    let id = em_loja(loja, async |tx| {
        db::query!(tx, "SELECT id FROM vendas WHERE numero = {numero}")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("venda");
    Ok((id, uuid))
}

/// Paga R$ 10,00 em dinheiro e R$ 11,00 no cartão.
async fn pagar(app: &Application, sessao: &TestResponse, loja: i64, uuid: &str, sequencia: i64) {
    let id = format!("0195f4a0-0000-7000-8000-00000052{sequencia:04}");
    let resultado = enviar(
        app,
        sessao,
        vec![evento(
            id,
            loja,
            "pagamento_registrado",
            sequencia,
            json!({ "venda": uuid, "partes": [
                { "forma": "dinheiro", "valor_centavos": 1000, "recebido_centavos": 1000 },
                { "forma": "cartao", "valor_centavos": 1100, "cartao_tipo": "debito", "bandeira": "Visa" },
            ]}),
        )],
    )
    .await;
    assert_eq!(resultado[0]["estado"], "confirmado", "{resultado:?}");
}

async fn abrir_caixa(app: &Application, sessao: &TestResponse) {
    app.post("/caixas")
        .with_cookies_from(sessao)
        .json(&json!({ "aparelho": "A1B2", "valor_inicial_centavos": 10000 }))
        .await
        .assert_redirect_to("/caixa");
}

async fn corrigir(app: &Application, sessao: &TestResponse, venda: i64, dados: Value) -> TestResponse {
    app.post(&format!("/vendas/{venda}/correcoes"))
        .with_cookies_from(sessao)
        .header("referer", format!("/vendas/{venda}"))
        .json(&dados)
        .await
}

async fn situacao(loja: i64, venda: i64) -> laravel::Result<String> {
    Ok(em_loja(loja, async |tx| {
        db::query!(tx, "SELECT situacao FROM vendas WHERE id = {venda}")
            .scalar::<String>()
            .await
    })
    .await?
    .expect("venda"))
}

async fn saidas(loja: i64, venda: i64) -> laravel::Result<Vec<(String, String, i64)>> {
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT acao, forma, valor_centavos FROM saidas_de_correcao WHERE venda_id = {venda} ORDER BY id"
        )
        .select_as::<(String, String, i64)>()
        .await
    })
    .await
}

/// (acao, quem pediu, quem autorizou, motivo, estado anterior) das auditorias da loja.
async fn auditorias(loja: i64) -> laravel::Result<Vec<(String, String, String, String, Option<String>)>> {
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT a.acao, u.email, z.email, a.motivo, a.valor_anterior
             FROM auditorias a JOIN users u ON u.id = a.usuario_id JOIN users z ON z.id = a.autorizador_id
             ORDER BY a.id"
        )
        .select_as::<(String, String, String, String, Option<String>)>()
        .await
    })
    .await
}

async fn registrado(app: &Application, sessao: &TestResponse) -> (i64, i64) {
    let pagina = app.get("/caixa").with_cookies_from(sessao).await;
    let mut registrado = (0, 0);
    pagina.assert_inertia().satisfies("registrados.0", |caixa: Value| {
        registrado = (caixa["dinheiro"].as_i64().unwrap(), caixa["cartao"].as_i64().unwrap());
        true
    });
    registrado
}

// CA1: as quatro ações exigem motivo; vendedor precisa de Gerente ou Proprietário autorizando na
// hora; Gerente e Proprietário autorizam a própria correção; o contador não corrige.
#[laravel::test]
async fn correcao_exige_motivo_e_autorizacao_na_hora(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let (venda, uuid) = vender(&app, &vendedor, ze, 1).await?;
    abrir_caixa(&app, &vendedor).await;
    pagar(&app, &vendedor, ze, &uuid, 11).await;

    for acao in ["cancelamento", "estorno", "devolucao", "reabertura"] {
        corrigir(&app, &vendedor, venda, json!({ "acao": acao, "motivo": "  " }))
            .await
            .assert_invalid_messages(&[("motivo", "Informe o motivo.")]);
    }
    for acao in ["cancelamento", "estorno", "devolucao", "reabertura"] {
        corrigir(
            &app,
            &vendedor,
            venda,
            json!({ "acao": acao, "motivo": "Cliente desistiu" }),
        )
        .await
        .assert_invalid_messages(&[("email", "Informe o e-mail de quem autoriza.")]);
    }
    corrigir(
        &app,
        &vendedor,
        venda,
        json!({ "acao": "estorno", "motivo": "Cliente desistiu", "email": "vendedor@lancheriadoze.test",
                "senha": SENHA_DEMONSTRACAO }),
    )
    .await
    .assert_invalid_messages(&[("email", "Só Gerente ou Proprietário desta loja pode autorizar.")]);
    corrigir(
        &app,
        &vendedor,
        venda,
        json!({ "acao": "estorno", "motivo": "Cliente desistiu", "email": "gerente@lancheriadoze.test",
                "senha": "errada" }),
    )
    .await
    .assert_invalid_messages(&[("email", "E-mail ou senha de quem autoriza não conferem.")]);
    let contador = entrar(&app, "contador@lancheiro.test").await;
    let contador = app
        .post("/lojas/ativa")
        .with_cookies_from(&contador)
        .form([("loja_id", ze.to_string())])
        .await;
    corrigir(&app, &contador, venda, json!({ "acao": "estorno", "motivo": "Teste" }))
        .await
        .assert_forbidden();
    assert_eq!(situacao(ze, venda).await?, "paga", "nada mudou sem autorização");
    assert_eq!(saidas(ze, venda).await?, vec![]);
    assert_eq!(auditorias(ze).await?.len(), 0);

    corrigir(
        &app,
        &vendedor,
        venda,
        json!({ "acao": "estorno", "motivo": "Cliente desistiu", "email": "gerente@lancheriadoze.test",
                "senha": SENHA_DEMONSTRACAO }),
    )
    .await
    .assert_redirect_to(&format!("/vendas/{venda}"));
    assert_eq!(situacao(ze, venda).await?, "estornada");

    // Gerente corrige sem pedir a ninguém: ele mesmo é o autorizador.
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    let (outra, _) = vender(&app, &gerente, ze, 2).await?;
    corrigir(
        &app,
        &gerente,
        outra,
        json!({ "acao": "cancelamento", "motivo": "Lançada errada" }),
    )
    .await
    .assert_redirect_to(&format!("/vendas/{outra}"));
    assert_eq!(situacao(ze, outra).await?, "cancelada");
    let registro = auditorias(ze).await?;
    assert_eq!(
        registro
            .iter()
            .map(|(acao, quem, autorizou, _, _)| (acao.as_str(), quem.as_str(), autorizou.as_str()))
            .collect::<Vec<_>>(),
        [
            ("estorno", "vendedor@lancheriadoze.test", "gerente@lancheriadoze.test"),
            (
                "cancelamento",
                "gerente@lancheriadoze.test",
                "gerente@lancheriadoze.test"
            ),
        ]
    );
    Ok(())
}

// CA2: cancelamento e estorno lançam no caixa a saída de cada forma paga; devolução lança o valor
// dos itens devolvidos; cancelar venda em aberto sem pagamento não mexe no caixa.
#[laravel::test]
async fn caixa_recebe_a_saida_por_forma_de_pagamento(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    abrir_caixa(&app, &gerente).await;
    let (estornada, uuid) = vender(&app, &gerente, ze, 1).await?;
    pagar(&app, &gerente, ze, &uuid, 11).await;
    let (devolvida, uuid) = vender(&app, &gerente, ze, 2).await?;
    pagar(&app, &gerente, ze, &uuid, 21).await;
    let (em_aberto, _) = vender(&app, &gerente, ze, 3).await?;
    assert_eq!(registrado(&app, &gerente).await, (10000 + 2000, 2200));

    corrigir(
        &app,
        &gerente,
        estornada,
        json!({ "acao": "estorno", "motivo": "Cobrança em dobro" }),
    )
    .await
    .assert_redirect_to(&format!("/vendas/{estornada}"));
    assert_eq!(
        saidas(ze, estornada).await?,
        vec![
            ("estorno".into(), "dinheiro".into(), 1000),
            ("estorno".into(), "cartao".into(), 1100)
        ]
    );
    assert_eq!(registrado(&app, &gerente).await, (10000 + 1000, 1100));

    let item = em_loja(ze, async |tx| {
        db::query!(tx, "SELECT id FROM itens_da_venda WHERE venda_id = {devolvida}")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("item");
    corrigir(
        &app,
        &gerente,
        devolvida,
        json!({ "acao": "devolucao", "motivo": "Refri quente", "itens": [{ "item_id": item, "quantidade": 2 }] }),
    )
    .await
    .assert_redirect_to(&format!("/vendas/{devolvida}"));
    assert_eq!(
        saidas(ze, devolvida).await?,
        vec![
            ("devolucao".into(), "dinheiro".into(), 1000),
            ("devolucao".into(), "cartao".into(), 400)
        ],
        "dois refrigerantes (R$ 14,00), dos pagamentos mais antigos primeiro"
    );
    assert_eq!(situacao(ze, devolvida).await?, "paga");
    assert_eq!(registrado(&app, &gerente).await, (10000, 700));

    corrigir(
        &app,
        &gerente,
        em_aberto,
        json!({ "acao": "cancelamento", "motivo": "Cliente foi embora" }),
    )
    .await
    .assert_redirect_to(&format!("/vendas/{em_aberto}"));
    assert_eq!(situacao(ze, em_aberto).await?, "cancelada");
    assert_eq!(saidas(ze, em_aberto).await?, vec![]);
    assert_eq!(registrado(&app, &gerente).await, (10000, 700));

    app.get(&format!("/vendas/{devolvida}"))
        .with_cookies_from(&gerente)
        .await
        .assert_inertia()
        .component("Vendas/Index")
        .equals("venda.itens.0.devolvidos", 2)
        .has_count("venda.saidas", 2)
        .equals("autoriza_sozinho", true);
    Ok(())
}

// CA3: a reabertura volta a venda para aberta e desfaz o efeito no caixa; a venda reaberta é paga
// de novo no PDV.
#[laravel::test]
async fn reabertura_volta_para_aberta_e_desfaz_o_caixa(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    abrir_caixa(&app, &dono).await;
    let (venda, uuid) = vender(&app, &dono, ze, 1).await?;
    pagar(&app, &dono, ze, &uuid, 11).await;
    assert_eq!(registrado(&app, &dono).await, (11000, 1100));

    corrigir(
        &app,
        &dono,
        venda,
        json!({ "acao": "reabertura", "motivo": "Trocar a forma de pagamento" }),
    )
    .await
    .assert_redirect_to(&format!("/vendas/{venda}"));
    assert_eq!(situacao(ze, venda).await?, "pendente");
    assert_eq!(registrado(&app, &dono).await, (10000, 0), "o recebido saiu do caixa");
    app.get(&format!("/vendas/{venda}"))
        .with_cookies_from(&dono)
        .await
        .assert_inertia()
        .equals("venda.situacao", "pendente")
        .equals("venda.pagamentos.0.desfeito", true);

    pagar(&app, &dono, ze, &uuid, 12).await;
    assert_eq!(situacao(ze, venda).await?, "paga");
    assert_eq!(
        registrado(&app, &dono).await,
        (11000, 1100),
        "o caixa conta o pagamento novo uma vez"
    );
    corrigir(&app, &dono, venda, json!({ "acao": "reabertura", "motivo": "De novo" }))
        .await
        .assert_redirect_to(&format!("/vendas/{venda}"));
    corrigir(
        &app,
        &dono,
        venda,
        json!({ "acao": "reabertura", "motivo": "Mais uma" }),
    )
    .await
    .assert_invalid_messages(&[("acao", "A venda já está aberta.")]);
    Ok(())
}

// CA4: a auditoria registra usuário, motivo, autorizador, data e hora e o estado anterior.
#[laravel::test]
async fn auditoria_guarda_o_estado_anterior(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    abrir_caixa(&app, &vendedor).await;
    let (venda, uuid) = vender(&app, &vendedor, ze, 1).await?;
    pagar(&app, &vendedor, ze, &uuid, 11).await;
    corrigir(
        &app,
        &vendedor,
        venda,
        json!({ "acao": "cancelamento", "motivo": "Pedido em duplicidade", "email": "proprietario@lancheriadoze.test",
                "senha": SENHA_DEMONSTRACAO }),
    )
    .await
    .assert_redirect_to(&format!("/vendas/{venda}"));

    let (acao, quem, autorizou, motivo, anterior) = auditorias(ze).await?.remove(0);
    assert_eq!(acao, "cancelamento");
    assert_eq!(quem, "vendedor@lancheriadoze.test");
    assert_eq!(autorizou, "proprietario@lancheriadoze.test");
    assert_eq!(motivo, "Venda A1B2-0001: Pedido em duplicidade");
    let anterior: Value = serde_json::from_str(&anterior.expect("estado anterior"))?;
    assert_eq!(anterior["situacao"], "paga");
    assert_eq!(anterior["total_centavos"], 2100);
    assert_eq!(anterior["pagamentos"][0]["forma"], "dinheiro");
    assert_eq!(anterior["pagamentos"][0]["no_caixa_centavos"], 1000);
    assert_eq!(anterior["itens"][0]["quantidade"], 3);
    let recente = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "SELECT created_at > now() - interval '1 minute' AND valor_novo = 'cancelada; saída do caixa R$ 21,00'
             FROM auditorias"
        )
        .scalar::<bool>()
        .await
    })
    .await?;
    assert_eq!(recente, Some(true), "data e hora da correção e o estado novo");
    Ok(())
}

// CA5: venda já revertida não é processada de novo; devolver mais do que sobrou é recusado; a
// correção não vai pela fila do aparelho (exige conexão); venda de outra pessoa (para o vendedor) e
// de outra loja não é alcançada.
#[laravel::test]
async fn venda_revertida_nao_e_processada_de_novo(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    abrir_caixa(&app, &gerente).await;
    let (venda, uuid) = vender(&app, &gerente, ze, 1).await?;
    pagar(&app, &gerente, ze, &uuid, 11).await;
    corrigir(
        &app,
        &gerente,
        venda,
        json!({ "acao": "cancelamento", "motivo": "Erro" }),
    )
    .await
    .assert_redirect_to(&format!("/vendas/{venda}"));
    for acao in ["cancelamento", "estorno", "devolucao", "reabertura"] {
        corrigir(&app, &gerente, venda, json!({ "acao": acao, "motivo": "De novo" }))
            .await
            .assert_invalid_messages(&[("acao", "Esta venda já foi cancelada.")]);
    }
    assert_eq!(saidas(ze, venda).await?.len(), 2, "a saída não foi lançada duas vezes");
    assert_eq!(auditorias(ze).await?.len(), 1);
    let pago_de_novo = enviar(
        &app,
        &gerente,
        vec![evento(
            "0195f4a0-0000-7000-8000-000000530001".into(),
            ze,
            "pagamento_registrado",
            12,
            json!({ "venda": uuid, "partes": [{ "forma": "dinheiro", "valor_centavos": 2100, "recebido_centavos": 2100 }] }),
        )],
    )
    .await;
    assert_eq!(
        pago_de_novo[0]["estado"], "rejeitado",
        "venda cancelada não recebe pagamento"
    );

    let (parcial, uuid) = vender(&app, &gerente, ze, 2).await?;
    pagar(&app, &gerente, ze, &uuid, 21).await;
    let item = em_loja(ze, async |tx| {
        db::query!(tx, "SELECT id FROM itens_da_venda WHERE venda_id = {parcial}")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("item");
    let devolver = |quantidade: i32| json!({ "acao": "devolucao", "motivo": "Troca", "itens": [{ "item_id": item, "quantidade": quantidade }] });
    corrigir(&app, &gerente, parcial, devolver(2))
        .await
        .assert_redirect_to(&format!("/vendas/{parcial}"));
    corrigir(&app, &gerente, parcial, devolver(2))
        .await
        .assert_invalid_messages(&[("acao", "Refrigerante lata: dá para devolver no máximo 1.")]);
    assert_eq!(saidas(ze, parcial).await?.len(), 2);

    // Exige conexão: a correção só existe como rota de servidor. Nenhum evento da fila do aparelho
    // (o caminho de quem está sem internet) corrige venda; o botão desligado sem internet está em
    // e2e/vendas.spec.ts.
    for (posicao, tipo) in [
        "venda_cancelada",
        "venda_estornada",
        "venda_devolvida",
        "venda_reaberta",
        "correcao_de_venda",
    ]
    .into_iter()
    .enumerate()
    {
        let pela_fila = enviar(
            &app,
            &gerente,
            vec![evento(
                format!("0195f4a0-0000-7000-8000-00000054000{posicao}"),
                ze,
                tipo,
                22 + posicao as i64,
                json!({ "venda": uuid, "acao": "estorno", "motivo": "Sem conexão" }),
            )],
        )
        .await;
        assert_eq!(pela_fila[0]["estado"], "rejeitado");
        assert_eq!(pela_fila[0]["motivo"], format!("Tipo de evento desconhecido: {tipo}"));
    }
    assert_eq!(situacao(ze, parcial).await?, "paga");
    assert_eq!(saidas(ze, parcial).await?.len(), 2);

    // Mesmo sem a trava da transação, o banco não deixa devolver mais do que foi vendido.
    let erro = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "UPDATE itens_da_venda SET devolvidos = quantidade + 1 WHERE venda_id = {parcial}"
        )
        .update()
        .await
    })
    .await
    .expect_err("devolução acima da quantidade");
    assert!(db::is_check_violation(&erro), "{erro}");

    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    corrigir(
        &app,
        &vendedor,
        parcial,
        json!({ "acao": "estorno", "motivo": "Teste", "email": "gerente@lancheriadoze.test", "senha": SENHA_DEMONSTRACAO }),
    )
    .await
    .assert_not_found();
    let dono_do_centro = entrar(&app, "proprietario@hamburgueriacentro.test").await;
    corrigir(
        &app,
        &dono_do_centro,
        parcial,
        json!({ "acao": "estorno", "motivo": "Teste" }),
    )
    .await
    .assert_not_found();
    app.get(&format!("/vendas/{parcial}"))
        .with_cookies_from(&dono_do_centro)
        .await
        .assert_not_found();
    assert_eq!(situacao(ze, parcial).await?, "paga");

    // Caixa já fechado não muda: a correção é recusada sem gravar.
    em_loja(ze, async |tx| {
        db::query!(tx, "UPDATE caixas SET fechado_em = now()").update().await
    })
    .await?;
    corrigir(
        &app,
        &gerente,
        parcial,
        json!({ "acao": "estorno", "motivo": "Depois do fechamento" }),
    )
    .await
    .assert_invalid_messages(&[(
        "acao",
        "O caixa em que esta venda foi paga já fechou: a correção não muda um caixa conferido.",
    )]);
    assert_eq!(situacao(ze, parcial).await?, "paga");
    Ok(())
}

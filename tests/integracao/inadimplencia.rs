//! Inadimplência, suspensão e reativação (H154, D-110).

use app::adapters::cobranca::{CobrancaExterna, CobrancaFalsa, EstadoDaCobranca};
use app::plataforma::assinaturas::aplicar_regua;
use app::seeders::SENHA_DEMONSTRACAO;
use app::tenant::na_plataforma;
use laravel::db;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

const TOKEN: &str = "token-de-teste-do-webhook-de-cobranca";

async fn entrar(app: &Application, email: &str) -> TestResponse {
    app.post("/login")
        .form([("email", email), ("password", SENHA_DEMONSTRACAO)])
        .await
}

async fn loja_do_ze() -> laravel::Result<(i64, String)> {
    Ok(na_plataforma(async |tx| {
        db::query!(
            tx,
            "SELECT id, public_id::text FROM lojas WHERE nome = 'Lancheria do Zé'"
        )
        .select_as::<(i64, String)>()
        .await
    })
    .await?
    .pop()
    .expect("loja do Zé"))
}

/// Assinatura com o estado e os dias em atraso pedidos (o seeder não cria assinatura). Em teste,
/// ainda sem assinatura no provedor.
async fn assinar(loja: i64, estado: &str, dias_em_atraso: i32) -> laravel::Result<()> {
    let externo = format!("assinatura_falsa_{loja}");
    na_plataforma(async |tx| {
        db::query!(
            tx,
            "INSERT INTO assinaturas (loja_id, plano_id, estado, em_atraso_desde, id_externo, teste_ate)
             SELECT {loja}, id, {estado}, current_date - {dias_em_atraso},
                    CASE WHEN {estado} <> 'teste' THEN {externo} END, now() + interval '3 days'
             FROM planos WHERE nome = 'Completo'
             ON CONFLICT (loja_id) DO UPDATE SET estado = EXCLUDED.estado,
                 em_atraso_desde = EXCLUDED.em_atraso_desde, teste_ate = EXCLUDED.teste_ate"
        )
        .statement()
        .await
    })
    .await?;
    Ok(())
}

async fn estado(loja: i64) -> laravel::Result<String> {
    Ok(na_plataforma(async |tx| {
        db::query!(tx, "SELECT estado::text FROM assinaturas WHERE loja_id = {loja}")
            .scalar::<String>()
            .await
    })
    .await?
    .unwrap_or_default())
}

async fn modo_de_abertura(app: &Application, sessao: &TestResponse) -> serde_json::Value {
    let resposta = app.get("/produtos").with_cookies_from(sessao).await;
    resposta.assert_ok();
    resposta.assert_inertia().prop("auth").cloned().unwrap_or_default()
}

// H154 CA1: em atraso mostra a faixa; restrita deixa a retaguarda só leitura e a operação vendendo.
#[laravel::test]
async fn restrita_continua_vendendo_e_nao_muda_a_retaguarda(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (loja, _) = loja_do_ze().await?;
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;

    assinar(loja, "em_atraso", 3).await?;
    let auth = modo_de_abertura(&app, &dono).await;
    assert_eq!(auth["assinatura"]["estado"], "em_atraso");
    assert!(
        auth["assinatura"]["faixa"]
            .as_str()
            .is_some_and(|faixa| faixa.ends_with("limitada em 4 dias.")),
        "{auth}"
    );

    assinar(loja, "restrita", 8).await?;
    app.put("/configuracoes/abertura")
        .with_cookies_from(&dono)
        .header("referer", "/configuracoes")
        .form([("modo", "manual")])
        .await
        .assert_redirect_to("/configuracoes");
    app.post("/cardapio-digital/pausa")
        .with_cookies_from(&dono)
        .header("referer", "/configuracoes")
        .form([("minutos", "30")])
        .await
        .assert_redirect_to("/configuracoes");
    let auth = modo_de_abertura(&app, &dono).await;
    assert_eq!(
        (
            auth["funcionamento"]["modo"].as_str(),
            auth["funcionamento"]["pausado"].as_bool(),
            auth["assinatura"]["estado"].as_str(),
        ),
        (Some("automatica"), Some(true), Some("restrita")),
        "a configuração não muda; a pausa (operação) vale"
    );
    app.get("/sync/catalogo")
        .with_cookies_from(&dono)
        .header("accept", "application/json")
        .await
        .assert_ok();
    // O PDV confere o estoque antes de vender: na restrita, isso também segue.
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    app.post("/estoque/conferencia")
        .with_cookies_from(&vendedor)
        .json(&json!({ "itens": [] }))
        .await
        .assert_ok();
    app.post("/produtos")
        .with_cookies_from(&dono)
        .header("accept", "application/json")
        .json(&json!({ "nome": "Novo" }))
        .await
        .assert_status(423);
    Ok(())
}

// H154 CA1, CA2 e CA3: suspensa só abre a assinatura; o cardápio diz que está indisponível; o
// pagamento confirmado reativa na hora, sem perder nada.
#[laravel::test]
async fn suspensa_so_abre_a_assinatura_e_o_pagamento_reativa(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (loja, publico) = loja_do_ze().await?;
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let produtos = async || {
        let resposta = app.get("/produtos").with_cookies_from(&dono).await;
        resposta.assert_ok();
        resposta.assert_inertia().prop("produtos").cloned()
    };
    let produtos_antes = produtos().await;
    assert!(produtos_antes.is_some());

    assinar(loja, "suspensa", 15).await?;
    app.get("/")
        .with_cookies_from(&dono)
        .await
        .assert_redirect_to("/assinatura");
    app.get("/pdv")
        .with_cookies_from(&vendedor)
        .await
        .assert_redirect_to("/assinatura");
    app.get("/assinatura")
        .with_cookies_from(&vendedor)
        .await
        .assert_forbidden();
    app.get("/assinatura")
        .with_cookies_from(&dono)
        .await
        .assert_inertia()
        .equals("situacao.estado", "suspensa")
        .equals("assinatura.plano", "Completo");
    app.get(format!("/cardapio/{publico}")).await.assert_status(410);

    let cobranca = format!("cob_{loja}_atrasada");
    CobrancaFalsa::lancar(CobrancaExterna {
        id: cobranca.clone(),
        assinatura: format!("assinatura_falsa_{loja}"),
        valor_centavos: 27900,
        vencimento: "2026-11-20".into(),
        estado: EstadoDaCobranca::Paga,
    });
    app.post("/webhooks/cobranca")
        .header("asaas-access-token", TOKEN)
        .json(json!({ "id": format!("ev_{loja}_pago"), "event": "PAYMENT_RECEIVED", "payment": { "id": cobranca } }))
        .await
        .assert_ok();
    assert_eq!(estado(loja).await?, "ativa");
    app.get("/produtos")
        .with_cookies_from(&dono)
        .await
        .assert_inertia()
        .equals("auth.assinatura.faixa", serde_json::Value::Null);
    assert_eq!(produtos().await, produtos_antes, "reativada, a loja não perdeu nada");
    // Volta ao normal: a demonstração não publica o cardápio.
    app.get(format!("/cardapio/{publico}")).await.assert_not_found();
    Ok(())
}

// H154 CA1: a régua das 4 h anda pelos dias e só para a frente; teste vencido vira restrita.
#[laravel::test]
async fn regua_da_inadimplencia_na_troca_do_dia(_app: Application) -> laravel::Result<()> {
    let mut lojas = Vec::new();
    for (nome, estado, dias) in [
        ("Atraso curto", "em_atraso", 2),
        ("Atraso longo", "em_atraso", 8),
        ("Restrita antiga", "restrita", 15),
        ("Suspensa antiga", "suspensa", 61),
        ("Ativa", "ativa", 0),
    ] {
        let loja = crate::comum::criar_loja(nome).await?.id;
        assinar(loja, estado, dias).await?;
        lojas.push(loja);
    }
    let vencida = crate::comum::criar_loja("Teste vencido").await?.id;
    assinar(vencida, "teste", 0).await?;
    na_plataforma(async |tx| {
        db::query!(
            tx,
            "UPDATE assinaturas SET teste_ate = now() - interval '1 hour', em_atraso_desde = NULL
             WHERE loja_id = {vencida}"
        )
        .statement()
        .await
    })
    .await?;

    assert_eq!(aplicar_regua().await?, 4);
    let mut estados = Vec::new();
    for loja in lojas.iter().chain([&vencida]) {
        estados.push(estado(*loja).await?);
    }
    assert_eq!(
        estados,
        ["em_atraso", "restrita", "suspensa", "cancelada", "ativa", "restrita"]
    );
    assert_eq!(aplicar_regua().await?, 0, "rodar de novo no mesmo dia não muda nada");
    Ok(())
}

// A loja escolhe o plano pela própria tela; só quem tem a permissão de assinatura.
#[laravel::test]
async fn dono_escolhe_o_plano_pela_tela_da_assinatura(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (loja, _) = loja_do_ze().await?;
    assinar(loja, "teste", 0).await?;
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    let balcao = na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM planos WHERE nome = 'Balcão'")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("plano Balcão");

    app.put("/assinatura")
        .with_cookies_from(&gerente)
        .form([("plano_id", balcao.to_string())])
        .await
        .assert_forbidden();
    app.put("/assinatura")
        .with_cookies_from(&dono)
        .form([("plano_id", balcao.to_string())])
        .await
        .assert_redirect_to("/assinatura");
    app.get("/assinatura")
        .with_cookies_from(&dono)
        .await
        .assert_inertia()
        .equals("assinatura.plano", "Balcão");
    app.get("/configuracoes")
        .with_cookies_from(&dono)
        .await
        .assert_inertia()
        .equals("bloqueios.mesa", "Não faz parte do plano Balcão.");
    Ok(())
}

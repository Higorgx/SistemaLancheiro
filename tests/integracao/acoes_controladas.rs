//! Ações controladas da equipe sobre a assinatura (H156, D-112).

use crate::comum;
use crate::plataforma::da_equipe;

use app::adapters::cobranca::{CobrancaExterna, CobrancaFalsa, EstadoDaCobranca};
use app::models::Modelo;
use app::plataforma::Papel;
use app::tenant::{em_loja, na_plataforma};
use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

async fn estado(loja: i64) -> laravel::Result<(String, i64)> {
    Ok(na_plataforma(async |tx| {
        db::query!(
            tx,
            "SELECT estado::text, dias_estendidos::bigint FROM assinaturas WHERE loja_id = {loja}"
        )
        .select_as::<(String, i64)>()
        .await
    })
    .await?
    .pop()
    .expect("assinatura"))
}

async fn na_auditoria_da_loja(loja: i64) -> laravel::Result<Vec<String>> {
    Ok(em_loja(loja, async |tx| {
        db::query!(tx, "SELECT acao::text FROM auditorias ORDER BY id")
            .select_as::<(String,)>()
            .await
    })
    .await?
    .into_iter()
    .map(|(acao,)| acao)
    .collect())
}

// H156 CA1: estender teste (com teto), suspender (só o dono, com o nome digitado) e reativar, cada
// um conforme o papel, com motivo, nas duas auditorias.
#[laravel::test]
async fn estender_suspender_e_reativar_conforme_o_papel(app: Application) -> laravel::Result<()> {
    let fila = laravel::mail::fake();
    let dona = comum::criar_usuario_com_senha("Rita", "rita@lanche.test").await?;
    let loja = app::lojas::criar_para(&dona, "Lanche da Rita", Modelo::SoDelivery)
        .await?
        .id;
    let (_, dono) = da_equipe(&app, "Ana", "ana@lancheiro.test", Papel::Dono).await;
    let (_, financeiro) = da_equipe(&app, "Caio", "caio@lancheiro.test", Papel::Financeiro).await;
    let (_, suporte) = da_equipe(&app, "Bia", "bia@lancheiro.test", Papel::Suporte).await;
    let ficha = format!("/plataforma/lojas/{loja}");
    let extensao = format!("{ficha}/extensoes-de-teste");

    app.post(&extensao)
        .with_cookies_from(&suporte)
        .form([("dias", "10"), ("motivo", "Pediu mais tempo")])
        .await
        .assert_forbidden();
    app.post(&extensao)
        .with_cookies_from(&financeiro)
        .form([("dias", "20"), ("motivo", "Pediu mais tempo")])
        .await
        .assert_redirect_to(&ficha);
    app.post(&extensao)
        .with_cookies_from(&financeiro)
        .form([("dias", "11"), ("motivo", "De novo")])
        .await
        .assert_invalid(&["dias"]);
    assert_eq!(estado(loja).await?, ("teste".into(), 20));
    // A dona fica sabendo por e-mail, além da auditoria (D-112).
    fila.assert_queued_where::<app::plataforma::AvisoDaPlataforma>(|aviso| {
        aviso.has_to("rita@lanche.test")
            && aviso.mailable().loja == "Lanche da Rita"
            && aviso.mailable().texto == "Teste grátis estendido em 20 dias: Pediu mais tempo"
    });

    let suspensao = format!("{ficha}/suspensao");
    app.post(&suspensao)
        .with_cookies_from(&financeiro)
        .form([("nome", "Lanche da Rita"), ("motivo", "Fraude")])
        .await
        .assert_forbidden();
    app.post(&suspensao)
        .with_cookies_from(&dono)
        .form([("nome", "Lanche da Ritaa"), ("motivo", "Fraude")])
        .await
        .assert_invalid(&["nome"]);
    app.post(&suspensao)
        .with_cookies_from(&dono)
        .form([("nome", "Lanche da Rita"), ("motivo", "Cartão contestado")])
        .await
        .assert_redirect_to(&ficha);
    assert_eq!(estado(loja).await?.0, "suspensa");

    app.post(format!("{ficha}/reativacao"))
        .with_cookies_from(&financeiro)
        .form([("motivo", "Contestação resolvida")])
        .await
        .assert_redirect_to(&ficha);
    assert_eq!(estado(loja).await?.0, "ativa");

    app.get(&ficha)
        .with_cookies_from(&dono)
        .await
        .assert_inertia()
        .equals("ficha.historico.0.acao", "loja_reativar")
        .equals("ficha.historico.1.acao", "loja_suspender")
        .equals("ficha.historico.2.acao", "teste_estender");
    assert_eq!(
        na_auditoria_da_loja(loja).await?,
        ["teste_estendido", "loja_suspensa", "loja_reativada"]
    );
    Ok(())
}

// H156 CA1: pagamento por fora quita a cobrança vencida, reativa e o provedor não desfaz.
#[laravel::test]
async fn pagamento_por_fora_quita_e_o_provedor_nao_desfaz(app: Application) -> laravel::Result<()> {
    let dona = comum::criar_usuario_com_senha("Rita", "rita@lanche.test").await?;
    let loja = app::lojas::criar_para(&dona, "Lanche da Rita", Modelo::SoDelivery)
        .await?
        .id;
    let (_, financeiro) = da_equipe(&app, "Caio", "caio@lancheiro.test", Papel::Financeiro).await;
    let (_, suporte) = da_equipe(&app, "Bia", "bia@lancheiro.test", Papel::Suporte).await;
    let plano = na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM planos WHERE nome = 'Delivery'")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("plano");
    app.put(format!("/plataforma/lojas/{loja}/plano"))
        .with_cookies_from(&financeiro)
        .form([("plano_id", plano.to_string()), ("motivo", "Escolheu".to_string())])
        .await
        .assert_redirect();

    let vencida = CobrancaExterna {
        id: format!("cob_{loja}_v"),
        assinatura: format!("assinatura_falsa_{loja}"),
        valor_centavos: 18900,
        vencimento: "2026-11-01".into(),
        estado: EstadoDaCobranca::Vencida,
    };
    CobrancaFalsa::lancar(vencida.clone());
    let evento = |id: &str| json!({ "id": id, "event": "PAYMENT_OVERDUE", "payment": { "id": vencida.id } });
    app.post("/webhooks/cobranca")
        .header("asaas-access-token", "token-de-teste-do-webhook-de-cobranca")
        .json(evento(&format!("ev_{loja}_a")))
        .await
        .assert_ok();
    assert_eq!(estado(loja).await?.0, "em_atraso");
    let cobranca = na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM cobrancas_da_assinatura WHERE loja_id = {loja}")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("cobrança");

    let rota = format!("/plataforma/lojas/{loja}/pagamentos-por-fora");
    let pagamento = json!({ "cobranca_id": cobranca, "valor_centavos": 18900, "motivo": "Pix direto na conta" });
    app.post(&rota)
        .with_cookies_from(&suporte)
        .json(pagamento.clone())
        .await
        .assert_forbidden();
    app.post(&rota)
        .with_cookies_from(&financeiro)
        .json(pagamento.clone())
        .await
        .assert_redirect();
    assert_eq!(estado(loja).await?.0, "ativa");
    assert!(
        na_auditoria_da_loja(loja)
            .await?
            .contains(&"pagamento_registrado".to_string())
    );
    app.post(&rota)
        .with_cookies_from(&financeiro)
        .json(pagamento)
        .await
        .assert_invalid(&["cobranca_id"]);

    // O provedor ainda acha que está vencida: o aviso repetido não desfaz o pagamento manual.
    app.post("/webhooks/cobranca")
        .header("asaas-access-token", "token-de-teste-do-webhook-de-cobranca")
        .json(evento(&format!("ev_{loja}_b")))
        .await
        .assert_ok();
    assert_eq!(estado(loja).await?.0, "ativa");
    Ok(())
}

// Revisão da F22: suspensão manual não cai com pagamento confirmado pelo provedor, e a reativação
// não volta a atraso no próximo aviso da mesma cobrança vencida.
#[laravel::test]
async fn provedor_nao_desfaz_suspensao_nem_reativacao_manuais(app: Application) -> laravel::Result<()> {
    let dona = comum::criar_usuario_com_senha("Rita", "rita@lanche.test").await?;
    let loja = app::lojas::criar_para(&dona, "Lanche da Rita", Modelo::SoDelivery)
        .await?
        .id;
    let (_, dono) = da_equipe(&app, "Ana", "ana@lancheiro.test", Papel::Dono).await;
    let plano = na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM planos WHERE nome = 'Delivery'")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("plano");
    let ficha = format!("/plataforma/lojas/{loja}");
    app.put(format!("{ficha}/plano"))
        .with_cookies_from(&dono)
        .form([("plano_id", plano.to_string()), ("motivo", "Escolheu".to_string())])
        .await
        .assert_redirect();
    let avisar = async |cobranca: &str, estado: EstadoDaCobranca, evento: &str| {
        CobrancaFalsa::lancar(CobrancaExterna {
            id: cobranca.into(),
            assinatura: format!("assinatura_falsa_{loja}"),
            valor_centavos: 18900,
            vencimento: "2026-11-01".into(),
            estado,
        });
        app.post("/webhooks/cobranca")
            .header("asaas-access-token", "token-de-teste-do-webhook-de-cobranca")
            .json(json!({ "id": evento, "event": "PAYMENT_UPDATED", "payment": { "id": cobranca } }))
            .await
            .assert_ok();
    };

    avisar(
        &format!("cob_{loja}_1"),
        EstadoDaCobranca::Vencida,
        &format!("ev_{loja}_1"),
    )
    .await;
    assert_eq!(estado(loja).await?.0, "em_atraso");
    app.post(format!("{ficha}/reativacao"))
        .with_cookies_from(&dono)
        .form([("motivo", "Combinado por telefone")])
        .await
        .assert_redirect_to(&ficha);
    avisar(
        &format!("cob_{loja}_1"),
        EstadoDaCobranca::Vencida,
        &format!("ev_{loja}_2"),
    )
    .await;
    assert_eq!(
        estado(loja).await?.0,
        "ativa",
        "a cobrança perdoada não volta a atrasar"
    );

    app.post(format!("{ficha}/suspensao"))
        .with_cookies_from(&dono)
        .form([("nome", "Lanche da Rita"), ("motivo", "Cartão contestado")])
        .await
        .assert_redirect_to(&ficha);
    avisar(
        &format!("cob_{loja}_2"),
        EstadoDaCobranca::Paga,
        &format!("ev_{loja}_3"),
    )
    .await;
    assert_eq!(
        estado(loja).await?.0,
        "suspensa",
        "pagamento não desfaz suspensão manual"
    );
    Ok(())
}

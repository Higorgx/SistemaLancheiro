//! Assinatura com teste grátis, troca de plano pelo provedor e webhook de cobrança (H153, D-108).

use crate::comum;
use crate::plataforma::da_equipe;

use app::adapters::cobranca::{CobrancaExterna, CobrancaFalsa, EstadoDaCobranca};
use app::models::Modelo;
use app::plataforma::Papel;
use app::tenant::na_plataforma;
use laravel::db;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

const TOKEN: &str = "token-de-teste-do-webhook-de-cobranca";

#[derive(Debug, PartialEq, db::FromRow)]
struct Assinatura {
    plano: String,
    estado: String,
    id_externo: Option<String>,
    dias_de_teste: Option<i32>,
    vencimento: Option<String>,
    em_atraso_desde: Option<String>,
}

async fn assinatura(loja: i64) -> laravel::Result<Assinatura> {
    Ok(na_plataforma(async |tx| {
        db::query!(
            tx,
            "SELECT p.nome AS plano, a.estado, a.id_externo,
                    (a.teste_ate::date - now()::date)::int AS dias_de_teste,
                    a.vencimento::text, a.em_atraso_desde::text
             FROM assinaturas a JOIN planos p ON p.id = a.plano_id WHERE a.loja_id = {loja}"
        )
        .select_as::<Assinatura>()
        .await
    })
    .await?
    .pop()
    .expect("assinatura"))
}

async fn webhook(app: &Application, token: &str, evento: serde_json::Value) -> TestResponse {
    app.post("/webhooks/cobranca")
        .header("asaas-access-token", token)
        .json(evento)
        .await
}

fn evento(id: &str, tipo: &str, cobranca: &str) -> serde_json::Value {
    json!({ "id": id, "event": tipo, "payment": { "id": cobranca, "value": 999999 } })
}

// H153 CA1 e CA2: a loja nova nasce em teste no plano do teste; trocar plano cria a assinatura no
// provedor e, depois, só muda o valor.
#[laravel::test]
async fn loja_nova_em_teste_e_troca_de_plano_pelo_provedor(app: Application) -> laravel::Result<()> {
    let dona = comum::criar_usuario_com_senha("Rita", "rita@lanche.test").await?;
    let loja = app::lojas::criar_para(&dona, "Lanche da Rita", Modelo::SoDelivery)
        .await?
        .id;
    assert_eq!(
        assinatura(loja).await?,
        Assinatura {
            plano: "Completo".into(),
            estado: "teste".into(),
            id_externo: None,
            dias_de_teste: Some(14),
            vencimento: None,
            em_atraso_desde: None,
        }
    );

    let delivery = plano("Delivery").await?;
    let (_, suporte) = da_equipe(&app, "Bia", "bia@lancheiro.test", Papel::Suporte).await;
    let (_, financeiro) = da_equipe(&app, "Caio", "caio@lancheiro.test", Papel::Financeiro).await;
    let rota = format!("/plataforma/lojas/{loja}/plano");
    let troca = |plano: i64| {
        [
            ("plano_id", plano.to_string()),
            ("motivo", "Pedido da dona por e-mail".to_string()),
        ]
    };
    app.put(&rota)
        .with_cookies_from(&suporte)
        .form(troca(delivery))
        .await
        .assert_forbidden();
    app.put(&rota)
        .with_cookies_from(&financeiro)
        .form(troca(delivery))
        .await
        .assert_redirect_to(format!("/plataforma/lojas/{loja}"));
    let externo = format!("assinatura_falsa_{loja}");
    assert_eq!(CobrancaFalsa::assinatura(&externo), Some(("Delivery".into(), 18900)));
    let depois = assinatura(loja).await?;
    assert_eq!(
        (depois.plano.as_str(), depois.id_externo.as_deref()),
        ("Delivery", Some(externo.as_str()))
    );

    app.put(&rota)
        .with_cookies_from(&financeiro)
        .form(troca(plano("Balcão").await?))
        .await
        .assert_redirect_to(format!("/plataforma/lojas/{loja}"));
    assert_eq!(CobrancaFalsa::assinatura(&externo), Some(("Balcão".into(), 11900)));

    // Plano fechado para lojas novas não entra.
    na_plataforma(async |tx| {
        db::query!(tx, "UPDATE planos SET ativo = false WHERE nome = 'Delivery'")
            .statement()
            .await
    })
    .await?;
    app.put(&rota)
        .with_cookies_from(&financeiro)
        .form(troca(delivery))
        .await
        .assert_invalid(&["plano_id"]);
    app.get(format!("/plataforma/lojas/{loja}"))
        .with_cookies_from(&financeiro)
        .await
        .assert_inertia()
        .equals("ficha.assinatura.plano", "Balcão")
        .equals("ficha.historico.0.acao", "plano_trocar");
    Ok(())
}

async fn plano(nome: &str) -> laravel::Result<i64> {
    Ok(na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM planos WHERE nome = {nome}")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("plano"))
}

// H153 CA3: sem o token, nada entra; o evento repetido não faz nada; a cobrança é consultada no
// provedor, e o estado sai das cobranças guardadas, em qualquer ordem de chegada.
#[laravel::test]
async fn webhook_de_cobranca_confere_token_e_e_idempotente(app: Application) -> laravel::Result<()> {
    let dona = comum::criar_usuario_com_senha("Rita", "rita@lanche.test").await?;
    let loja = app::lojas::criar_para(&dona, "Lanche da Rita", Modelo::SoDelivery)
        .await?
        .id;
    let (_, financeiro) = da_equipe(&app, "Caio", "caio@lancheiro.test", Papel::Financeiro).await;
    app.put(format!("/plataforma/lojas/{loja}/plano"))
        .with_cookies_from(&financeiro)
        .form([
            ("plano_id", plano("Delivery").await?.to_string()),
            ("motivo", "Escolheu no fim do teste".into()),
        ])
        .await
        .assert_redirect_to(format!("/plataforma/lojas/{loja}"));
    let externo = format!("assinatura_falsa_{loja}");
    let cobranca = |id: &str, vencimento: &str, estado| CobrancaExterna {
        id: id.into(),
        assinatura: externo.clone(),
        valor_centavos: 18900,
        vencimento: vencimento.into(),
        estado,
    };
    let primeira = format!("cob_{loja}_1");

    webhook(&app, "", evento("ev1", "PAYMENT_CONFIRMED", &primeira))
        .await
        .assert_unauthorized();
    webhook(
        &app,
        "token-errado-mas-bem-comprido-demais",
        evento("ev1", "PAYMENT_CONFIRMED", &primeira),
    )
    .await
    .assert_unauthorized();

    // Forjado: o provedor não conhece a cobrança, então nada muda e o erro fica anotado.
    webhook(
        &app,
        TOKEN,
        evento(&format!("ev_{loja}_0"), "PAYMENT_CONFIRMED", &primeira),
    )
    .await
    .assert_ok();
    assert_eq!(assinatura(loja).await?.estado, "teste");

    CobrancaFalsa::lancar(cobranca(&primeira, "2026-12-15", EstadoDaCobranca::Paga));
    let confirmada = evento(&format!("ev_{loja}_1"), "PAYMENT_CONFIRMED", &primeira);
    webhook(&app, TOKEN, confirmada.clone()).await.assert_ok();
    webhook(&app, TOKEN, confirmada).await.assert_ok();
    let ativa = assinatura(loja).await?;
    assert_eq!(
        (ativa.estado.as_str(), ativa.vencimento.as_deref()),
        ("ativa", Some("2027-01-15"))
    );

    let segunda = format!("cob_{loja}_2");
    CobrancaFalsa::lancar(cobranca(&segunda, "2027-01-15", EstadoDaCobranca::Vencida));
    webhook(
        &app,
        TOKEN,
        evento(&format!("ev_{loja}_2"), "PAYMENT_OVERDUE", &segunda),
    )
    .await
    .assert_ok();
    let atrasada = assinatura(loja).await?;
    assert_eq!(
        (atrasada.estado.as_str(), atrasada.em_atraso_desde.as_deref()),
        ("em_atraso", Some("2027-01-15"))
    );

    CobrancaFalsa::lancar(cobranca(&segunda, "2027-01-15", EstadoDaCobranca::Paga));
    webhook(
        &app,
        TOKEN,
        evento(&format!("ev_{loja}_3"), "PAYMENT_RECEIVED", &segunda),
    )
    .await
    .assert_ok();
    let paga = assinatura(loja).await?;
    assert_eq!((paga.estado.as_str(), paga.em_atraso_desde), ("ativa", None));

    let (eventos, cobrancas, com_erro) = na_plataforma(async |tx| {
        let prefixo = format!("ev_{loja}_%");
        let eventos = db::query!(
            tx,
            "SELECT count(*) FROM eventos_de_cobranca WHERE id_evento LIKE {prefixo}"
        )
        .scalar::<i64>()
        .await?;
        let cobrancas = db::query!(
            tx,
            "SELECT count(*) FROM cobrancas_da_assinatura WHERE loja_id = {loja}"
        )
        .scalar::<i64>()
        .await?;
        let com_erro = db::query!(tx, "SELECT count(*) FROM eventos_de_cobranca WHERE erro IS NOT NULL")
            .scalar::<i64>()
            .await?;
        Ok((eventos, cobrancas, com_erro))
    })
    .await?;
    assert_eq!((eventos, cobrancas, com_erro), (Some(4), Some(2), Some(1)));
    Ok(())
}

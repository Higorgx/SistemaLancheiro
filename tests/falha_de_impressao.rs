// H45: falha de impressão, aviso e fila (RF-06 CA4 e erro, RF-18 CA4, RN-09, RNF-06). A falha fica em
// `falha` na fila e aparece no PDV com "Tentar de novo"; o documento falho só sai da fila impresso ou
// descartado com autorização e motivo.

mod comum;

use app::impressao::{criar_agente, enfileirar, fila_da_loja};
use app::seeders::SENHA_DEMONSTRACAO;
use app::tenant::{em_loja, na_plataforma};
use laravel::db;
use laravel::str::Uuid;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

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

async fn estado(loja: i64, documento: Uuid) -> laravel::Result<String> {
    Ok(em_loja(loja, async |tx| {
        db::query!(tx, "SELECT estado FROM documentos_impressao WHERE id = {documento}")
            .scalar::<String>()
            .await
    })
    .await?
    .expect("documento"))
}

/// Põe a comanda na fila e o agente informa que ela falhou.
async fn comanda_que_falhou(app: &Application, loja: i64, token: &str, conteudo: &str) -> laravel::Result<Uuid> {
    let documento = enfileirar(loja, "comanda_cozinha", conteudo, None).await?.id;
    app.post(&format!("/agente/documentos/{documento}/resultado"))
        .token(token)
        .json(&json!({ "resultado": "falha", "motivo": "Impressora sem papel" }))
        .await
        .assert_status(204);
    Ok(documento)
}

fn na_fila(documentos: &[app::impressao::DocumentoParaImprimir], documento: Uuid) -> bool {
    documentos.iter().any(|outro| outro.id == documento)
}

// CA1: a falha fica em `falha` na fila e aparece no PDV com o título e o motivo; "Tentar de novo" a
// devolve a pendente.
#[laravel::test]
async fn falha_aparece_no_pdv_e_tenta_de_novo(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = loja_do_ze().await?;
    let (_, token) = criar_agente(loja, "Caixa 1").await?;
    let documento = comanda_que_falhou(&app, loja, &token, "COZINHA - Pedido A1B2-0007\n1x X-Burger").await?;
    assert_eq!(estado(loja, documento).await?, "falha");
    assert!(na_fila(&fila_da_loja(loja).await?, documento));

    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    app.get("/pdv")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .has_count("impressoes_com_falha", 1)
        .equals("impressoes_com_falha.0.id", documento.to_string())
        .equals("impressoes_com_falha.0.titulo", "COZINHA - Pedido A1B2-0007")
        .equals("impressoes_com_falha.0.ultimo_erro", "Impressora sem papel")
        .equals("impressoes_com_falha.0.tentativas", 1);

    app.post(&format!("/impressoes/{documento}/nova-tentativa"))
        .with_cookies_from(&vendedor)
        .header("referer", "/pdv")
        .await
        .assert_redirect_to("/pdv");
    assert_eq!(estado(loja, documento).await?, "pendente");
    app.get("/pdv")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .has_count("impressoes_com_falha", 0);
    // Só documento em falha volta para a fila por aqui.
    app.post(&format!("/impressoes/{documento}/nova-tentativa"))
        .with_cookies_from(&vendedor)
        .await
        .assert_not_found();
    Ok(())
}

// CA2: o documento falho continua na fila até imprimir ou ser descartado; o descarte exige motivo e
// Gerente ou Proprietário autorizando, e fica na auditoria.
#[laravel::test]
async fn documento_falho_so_sai_impresso_ou_descartado_com_autorizacao(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = loja_do_ze().await?;
    let (_, token) = criar_agente(loja, "Caixa 1").await?;
    let descartar = comanda_que_falhou(&app, loja, &token, "COZINHA - Pedido A1B2-0008").await?;
    let imprimir = comanda_que_falhou(&app, loja, &token, "COZINHA - Pedido A1B2-0009").await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let pedir = |email: &str, senha: &str, motivo: &str| json!({ "email": email, "senha": senha, "motivo": motivo });

    app.post(&format!("/impressoes/{descartar}/descarte"))
        .with_cookies_from(&vendedor)
        .json(&pedir("gerente@lancheriadoze.test", SENHA_DEMONSTRACAO, ""))
        .await
        .assert_invalid(&["motivo"]);
    app.post(&format!("/impressoes/{descartar}/descarte"))
        .with_cookies_from(&vendedor)
        .json(&pedir(
            "vendedor@lancheriadoze.test",
            SENHA_DEMONSTRACAO,
            "Pedido cancelado",
        ))
        .await
        .assert_invalid_messages(&[("email", "Só Gerente ou Proprietário desta loja pode autorizar.")]);
    app.post(&format!("/impressoes/{descartar}/descarte"))
        .with_cookies_from(&vendedor)
        .json(&pedir("gerente@lancheriadoze.test", "senha-errada", "Pedido cancelado"))
        .await
        .assert_invalid_messages(&[("email", "E-mail ou senha de quem autoriza não conferem.")]);
    assert_eq!(estado(loja, descartar).await?, "falha");
    assert!(
        na_fila(&fila_da_loja(loja).await?, descartar),
        "sem descarte aceito, segue na fila"
    );

    app.post(&format!("/impressoes/{descartar}/descarte"))
        .with_cookies_from(&vendedor)
        .header("referer", "/pdv")
        .json(&pedir(
            "gerente@lancheriadoze.test",
            SENHA_DEMONSTRACAO,
            "Pedido cancelado",
        ))
        .await
        .assert_redirect_to("/pdv");
    assert_eq!(estado(loja, descartar).await?, "descartado");
    let auditoria = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT a.acao, u.email, g.email, a.motivo FROM documentos_impressao d
             JOIN auditorias a ON a.id = d.descarte_auditoria_id
             JOIN users u ON u.id = a.usuario_id JOIN users g ON g.id = a.autorizador_id
             WHERE d.id = {descartar}"
        )
        .select_as::<(String, String, String, String)>()
        .await
    })
    .await?;
    assert_eq!(
        auditoria,
        vec![(
            "descarte_de_impressao".to_string(),
            "vendedor@lancheriadoze.test".to_string(),
            "gerente@lancheriadoze.test".to_string(),
            format!("Documento {descartar}: Pedido cancelado"),
        )]
    );

    // O agente informa depois que imprimiu o descartado: segue descartado. O outro imprime e sai.
    for documento in [descartar, imprimir] {
        app.post(&format!("/agente/documentos/{documento}/resultado"))
            .token(&token)
            .json(&json!({ "resultado": "impresso" }))
            .await
            .assert_status(204);
    }
    assert_eq!(estado(loja, descartar).await?, "descartado");
    assert_eq!(estado(loja, imprimir).await?, "impresso");
    let fila = fila_da_loja(loja).await?;
    assert!(!na_fila(&fila, descartar) && !na_fila(&fila, imprimir));

    // Documento impresso ou descartado não é descartado de novo.
    app.post(&format!("/impressoes/{imprimir}/descarte"))
        .with_cookies_from(&vendedor)
        .json(&pedir("gerente@lancheriadoze.test", SENHA_DEMONSTRACAO, "Repetido"))
        .await
        .assert_not_found();
    Ok(())
}

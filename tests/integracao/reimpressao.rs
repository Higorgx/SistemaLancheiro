// H46: reimpressão auditada (RF-08 CA1, CA2 e erro, RF-18 CA5). A reimpressão é um documento novo
// ligado ao original, com quem pediu e quando; vendedor só reimprime o que gerou; contador é recusado.

use crate::comum;

use app::impressao::{MARCA_DE_REIMPRESSAO, criar_agente, enfileirar};
use app::seeders::SENHA_DEMONSTRACAO;
use app::tenant::{em_loja, na_plataforma};
use laravel::db;
use laravel::str::Uuid;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

async fn entrar(app: &Application, email: &str, senha: &str) -> TestResponse {
    app.post("/login").form([("email", email), ("password", senha)]).await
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

async fn id_de(email: &str) -> laravel::Result<i64> {
    let email = email.to_string();
    Ok(na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM users WHERE email = {email}")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("usuário"))
}

/// Documento gerado pela pessoa e já informado pelo agente com o resultado dado.
async fn documento(
    app: &Application,
    loja: i64,
    token: &str,
    titulo: &str,
    dono: i64,
    resultado: &str,
) -> laravel::Result<Uuid> {
    let id = enfileirar(loja, "comanda_cozinha", &format!("{titulo}\n1x X-Burger"), Some(dono))
        .await?
        .id;
    app.post(&format!("/agente/documentos/{id}/resultado"))
        .token(token)
        .json(&json!({ "resultado": resultado, "motivo": (resultado == "falha").then_some("Sem papel") }))
        .await
        .assert_status(204);
    Ok(id)
}

async fn reimprimir(app: &Application, sessao: &TestResponse, documento: Uuid) -> TestResponse {
    app.post(&format!("/impressoes/{documento}/reimpressao"))
        .with_cookies_from(sessao)
        .header("referer", "/impressoes")
        .await
}

// CA1: a reimpressão cria um documento novo, ligado ao original, de quem pediu e com data/hora; o
// original não muda; a tela Impressões mostra os dois.
#[laravel::test]
async fn reimpressao_cria_documento_novo_ligado_ao_original(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = loja_do_ze().await?;
    let (_, token) = criar_agente(loja, "Caixa 1").await?;
    let vendedor_id = id_de("vendedor@lancheriadoze.test").await?;
    let original = documento(
        &app,
        loja,
        &token,
        "COZINHA - Pedido A1B2-0010",
        vendedor_id,
        "impresso",
    )
    .await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test", SENHA_DEMONSTRACAO).await;

    let antes = em_loja(loja, async |tx| {
        db::query!(tx, "SELECT extract(epoch FROM now())::float8")
            .scalar::<f64>()
            .await
    })
    .await?
    .unwrap();
    reimprimir(&app, &vendedor, original)
        .await
        .assert_redirect_to("/impressoes");
    let linhas = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT id, original_id, usuario_id, estado, conteudo, extract(epoch FROM created_at)::float8 FROM documentos_impressao
             WHERE id = {original} OR original_id = {original} ORDER BY original_id NULLS FIRST"
        )
        .select_as::<(Uuid, Option<Uuid>, Option<i64>, String, String, f64)>()
        .await
    })
    .await?;
    assert_eq!(linhas.len(), 2, "{linhas:?}");
    let (copia, ligado_a, quem, estado, conteudo, horario) = linhas[1].clone();
    assert_ne!(copia, original);
    assert_eq!(ligado_a, Some(original));
    assert_eq!(quem, Some(vendedor_id));
    assert_eq!(estado, "pendente");
    assert_eq!(
        conteudo,
        format!("COZINHA - Pedido A1B2-0010\n1x X-Burger\n{MARCA_DE_REIMPRESSAO}")
    );
    assert!(
        horario >= antes && horario - antes < 60.0,
        "hora da reimpressão: {horario} (antes {antes})"
    );
    assert_eq!(linhas[0].3, "impresso", "o original não muda");

    app.get("/impressoes")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .component("Impressoes/Index")
        .has_count("documentos", 2)
        .satisfies("documentos", |documentos: Vec<serde_json::Value>| {
            let marcados: Vec<_> = documentos
                .iter()
                .map(|doc| {
                    (
                        doc["id"].as_str().unwrap().to_string(),
                        doc["reimpressao"].as_bool().unwrap(),
                    )
                })
                .collect();
            marcados.contains(&(copia.to_string(), true))
                && marcados.contains(&(original.to_string(), false))
                && documentos
                    .iter()
                    .all(|doc| doc["titulo"] == "COZINHA - Pedido A1B2-0010")
        });
    Ok(())
}

// CA2: o documento falho volta para a fila por "Tentar de novo"; reimprimir é para o que já saiu.
#[laravel::test]
async fn documento_falho_volta_para_a_fila(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = loja_do_ze().await?;
    let (_, token) = criar_agente(loja, "Caixa 1").await?;
    let vendedor_id = id_de("vendedor@lancheriadoze.test").await?;
    let falho = documento(&app, loja, &token, "COZINHA - Pedido A1B2-0011", vendedor_id, "falha").await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test", SENHA_DEMONSTRACAO).await;

    reimprimir(&app, &vendedor, falho).await.assert_invalid_messages(&[(
        "documento",
        "Este documento ainda não foi impresso. Se falhou, use Tentar de novo.",
    )]);
    app.post(&format!("/impressoes/{falho}/nova-tentativa"))
        .with_cookies_from(&vendedor)
        .header("referer", "/impressoes")
        .await
        .assert_redirect_to("/impressoes");
    let estado = em_loja(loja, async |tx| {
        db::query!(tx, "SELECT estado FROM documentos_impressao WHERE id = {falho}")
            .scalar::<String>()
            .await
    })
    .await?;
    assert_eq!(estado.as_deref(), Some("pendente"));
    assert!(
        app::impressao::fila_da_loja(loja)
            .await?
            .iter()
            .any(|doc| doc.id == falho)
    );
    Ok(())
}

// CA3 e erro: vendedor só reimprime e só vê o que gerou; gerente reimprime de qualquer pessoa;
// contador é recusado.
#[laravel::test]
async fn vendedor_so_reimprime_o_proprio_e_contador_e_recusado(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = loja_do_ze().await?;
    let (_, token) = criar_agente(loja, "Caixa 1").await?;
    let vendedor_id = id_de("vendedor@lancheriadoze.test").await?;
    let gerente_id = id_de("gerente@lancheriadoze.test").await?;
    let do_vendedor = documento(
        &app,
        loja,
        &token,
        "PAGAMENTO - Pedido A1B2-0012",
        vendedor_id,
        "impresso",
    )
    .await?;
    let do_gerente = documento(&app, loja, &token, "FECHAMENTO - caixa 3", gerente_id, "impresso").await?;

    let vendedor = entrar(&app, "vendedor@lancheriadoze.test", SENHA_DEMONSTRACAO).await;
    reimprimir(&app, &vendedor, do_gerente).await.assert_forbidden();
    app.get("/impressoes")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .has_count("documentos", 1)
        .equals("documentos.0.id", do_vendedor.to_string())
        .equals("so_proprios", true);

    let gerente = entrar(&app, "gerente@lancheriadoze.test", SENHA_DEMONSTRACAO).await;
    reimprimir(&app, &gerente, do_vendedor)
        .await
        .assert_redirect_to("/impressoes");
    app.get("/impressoes")
        .with_cookies_from(&gerente)
        .await
        .assert_inertia()
        .has_count("documentos", 3)
        .equals("so_proprios", false);

    // Contador só desta loja, para entrar direto nela.
    let contadora = comum::criar_usuario_com_senha("Carla Contadora", "contadora@lancheriadoze.test").await?;
    let contadora_id = contadora.id as i64;
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "INSERT INTO vinculos_loja_usuario (tenant_id, usuario_id, perfil_id, created_at, updated_at)
             VALUES ({loja}, {contadora_id}, (SELECT id FROM perfis WHERE chave = 'contador'), now(), now())"
        )
        .insert()
        .await?;
        Ok(())
    })
    .await?;
    let contador = entrar(&app, "contadora@lancheriadoze.test", "senha-forte-123").await;
    reimprimir(&app, &contador, do_vendedor).await.assert_forbidden();
    app.get("/impressoes")
        .with_cookies_from(&contador)
        .await
        .assert_forbidden();

    let reimpressoes = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT usuario_id FROM documentos_impressao WHERE original_id IS NOT NULL"
        )
        .select_as::<(Option<i64>,)>()
        .await
    })
    .await?;
    assert_eq!(
        reimpressoes,
        vec![(Some(gerente_id),)],
        "só a reimpressão do gerente entrou"
    );
    Ok(())
}

// H48: vários endereços por cliente (RF-25 CA3); endereço de cliente de outra loja não é acessível.

use app::seeders::SENHA_DEMONSTRACAO;
use app::tenant::{em_loja, na_plataforma};
use laravel::db;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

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

async fn criar_cliente(loja: i64, nome: &str) -> laravel::Result<i64> {
    let nome = nome.to_string();
    Ok(em_loja(loja, async move |tx| {
        db::query!(
            tx,
            "INSERT INTO clientes (tenant_id, nome, telefone, created_at, updated_at)
             VALUES ({loja}, {nome}, '11987654321', now(), now()) RETURNING id"
        )
        .scalar::<i64>()
        .await
    })
    .await?
    .expect("cliente"))
}

async fn enderecos(loja: i64) -> laravel::Result<Vec<(i64, String, Option<String>)>> {
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT cliente_id, logradouro || ', ' || numero || ' - ' || bairro || ', ' || cidade, referencia
             FROM enderecos_de_cliente ORDER BY id"
        )
        .select_as::<(i64, String, Option<String>)>()
        .await
    })
    .await
}

async fn adicionar(app: &Application, sessao: &TestResponse, cliente: i64, dados: serde_json::Value) -> TestResponse {
    app.post(&format!("/clientes/{cliente}/enderecos"))
        .with_cookies_from(sessao)
        .header("referer", format!("/clientes/{cliente}"))
        .json(&dados)
        .await
}

// CA1: o cliente tem um ou mais endereços (logradouro, número, bairro, cidade e referência opcional).
#[laravel::test]
async fn cliente_tem_um_ou_mais_enderecos(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let ana = criar_cliente(ze, "Ana Paula").await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;

    adicionar(
        &app,
        &vendedor,
        ana,
        json!({ "logradouro": " Rua das Flores ", "numero": "120", "bairro": "Centro", "cidade": "Porto Alegre",
                "referencia": "Portão azul" }),
    )
    .await
    .assert_redirect_to(&format!("/clientes/{ana}"));
    adicionar(
        &app,
        &vendedor,
        ana,
        json!({ "logradouro": "Av. Ipiranga", "numero": "s/n", "bairro": "Azenha", "cidade": "Porto Alegre",
                "referencia": "  " }),
    )
    .await
    .assert_redirect_to(&format!("/clientes/{ana}"));
    assert_eq!(
        enderecos(ze).await?,
        vec![
            (
                ana,
                "Rua das Flores, 120 - Centro, Porto Alegre".into(),
                Some("Portão azul".into())
            ),
            (ana, "Av. Ipiranga, s/n - Azenha, Porto Alegre".into(), None),
        ]
    );

    adicionar(
        &app,
        &vendedor,
        ana,
        json!({ "logradouro": "", "numero": "", "bairro": "", "cidade": "" }),
    )
    .await
    .assert_invalid_messages(&[
        ("logradouro", "Informe a rua ou avenida."),
        ("numero", "Informe o número (ou s/n)."),
        ("bairro", "Informe o bairro."),
        ("cidade", "Informe a cidade."),
    ]);
    assert_eq!(enderecos(ze).await?.len(), 2, "endereço incompleto não é salvo");

    app.get(&format!("/clientes/{ana}"))
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .component("Clientes/Show")
        .equals("cliente.nome", "Ana Paula")
        .has_count("enderecos", 2)
        .equals("enderecos.0.logradouro", "Rua das Flores")
        .equals("enderecos.0.referencia", "Portão azul")
        .equals("enderecos.1.numero", "s/n");
    Ok(())
}

// CA2: cliente e endereços de outra loja não aparecem nem recebem endereço novo (404).
#[laravel::test]
async fn endereco_de_cliente_de_outra_loja_nao_e_acessivel(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let centro = loja("Hamburgueria Centro").await?;
    let ana = criar_cliente(ze, "Ana Paula").await?;
    let dono_do_ze = entrar(&app, "proprietario@lancheriadoze.test").await;
    adicionar(
        &app,
        &dono_do_ze,
        ana,
        json!({ "logradouro": "Rua das Flores", "numero": "120", "bairro": "Centro", "cidade": "Porto Alegre" }),
    )
    .await
    .assert_redirect_to(&format!("/clientes/{ana}"));

    let dono_do_centro = entrar(&app, "proprietario@hamburgueriacentro.test").await;
    app.get(&format!("/clientes/{ana}"))
        .with_cookies_from(&dono_do_centro)
        .await
        .assert_not_found();
    adicionar(
        &app,
        &dono_do_centro,
        ana,
        json!({ "logradouro": "Rua Invasora", "numero": "1", "bairro": "Centro", "cidade": "Porto Alegre" }),
    )
    .await
    .assert_not_found();

    assert_eq!(enderecos(ze).await?.len(), 1, "o endereço da outra loja não muda");
    assert_eq!(
        enderecos(centro).await?,
        vec![],
        "nada foi gravado na loja de quem tentou"
    );
    Ok(())
}

// Mesmo com SQL direto, a loja não liga um endereço a cliente de outra loja (chave composta).
#[laravel::test]
async fn endereco_nao_se_liga_a_cliente_de_outra_loja_no_banco(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let centro = loja("Hamburgueria Centro").await?;
    let ana = criar_cliente(ze, "Ana Paula").await?;
    let erro = em_loja(centro, async |tx| {
        db::query!(
            tx,
            "INSERT INTO enderecos_de_cliente (tenant_id, cliente_id, logradouro, numero, bairro, cidade, created_at, updated_at)
             VALUES ({centro}, {ana}, 'Rua', '1', 'Centro', 'Porto Alegre', now(), now())"
        )
        .insert()
        .await
    })
    .await
    .expect_err("cliente de outra loja");
    assert!(db::is_foreign_key_violation(&erro), "{erro}");
    Ok(())
}

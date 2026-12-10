// H170: até 3 telefones por cliente, um deles o principal; os outros também acham o cliente.

use app::seeders::SENHA_DEMONSTRACAO;
use app::tenant::{em_loja, na_plataforma};
use app::whatsapp::{MensagemRecebida, registrar_mensagem};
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

async fn criar_cliente(loja: i64) -> laravel::Result<i64> {
    Ok(em_loja(loja, async |tx| {
        db::query!(
            tx,
            "INSERT INTO clientes (tenant_id, nome, telefone, created_at, updated_at)
             VALUES ({loja}, 'Ana Paula', '11987654321', now(), now()) RETURNING id"
        )
        .scalar::<i64>()
        .await
    })
    .await?
    .expect("cliente"))
}

async fn telefones(loja: i64, cliente: i64) -> laravel::Result<(String, Vec<String>)> {
    let linha = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT telefone, array_to_string(telefones_extras, ',') FROM clientes WHERE id = {cliente}"
        )
        .select_as::<(String, String)>()
        .await
    })
    .await?
    .remove(0);
    let extras = linha.1.split(',').filter(|t| !t.is_empty()).map(String::from).collect();
    Ok((linha.0, extras))
}

async fn salvar(app: &Application, sessao: &TestResponse, cliente: i64, dados: serde_json::Value) -> TestResponse {
    app.put(&format!("/clientes/{cliente}/telefones"))
        .with_cookies_from(sessao)
        .header("referer", format!("/clientes/{cliente}"))
        .json(&dados)
        .await
}

#[laravel::test]
async fn cliente_tem_ate_tres_telefones_com_um_principal(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let ana = criar_cliente(ze).await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;

    salvar(
        &app,
        &vendedor,
        ana,
        json!({ "telefone": "(11) 98765-4321", "telefone_2": "(51) 3333-4444", "telefone_3": "51 99888-7766",
                "principal": "2" }),
    )
    .await
    .assert_redirect_to(&format!("/clientes/{ana}"));
    assert_eq!(
        telefones(ze, ana).await?,
        ("5133334444".into(), vec!["11987654321".into(), "51998887766".into()])
    );
    app.get(&format!("/clientes/{ana}"))
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .equals("cliente.telefone", "5133334444")
        .equals("cliente.telefones_extras.1", "51998887766");

    salvar(
        &app,
        &vendedor,
        ana,
        json!({ "telefone": "11987654321", "telefone_2": "(11) 98765-4321" }),
    )
    .await
    .assert_invalid_messages(&[("telefone_2", "Este número já está na ficha do cliente.")]);
    salvar(
        &app,
        &vendedor,
        ana,
        json!({ "telefone": "11987654321", "telefone_3": "123" }),
    )
    .await
    .assert_invalid(&["telefone_3"]);
    salvar(
        &app,
        &vendedor,
        ana,
        json!({ "telefone": "11987654321", "telefone_2": "", "principal": "2" }),
    )
    .await
    .assert_invalid_messages(&[("telefone_2", "O telefone principal não pode ficar em branco.")]);

    // Apagar os extras deixa só o principal.
    salvar(
        &app,
        &vendedor,
        ana,
        json!({ "telefone": "11987654321", "telefone_2": "", "telefone_3": "" }),
    )
    .await
    .assert_redirect_to(&format!("/clientes/{ana}"));
    assert_eq!(telefones(ze, ana).await?, ("11987654321".into(), vec![]));

    let dono_do_centro = entrar(&app, "proprietario@hamburgueriacentro.test").await;
    salvar(&app, &dono_do_centro, ana, json!({ "telefone": "11912345678" }))
        .await
        .assert_not_found();
    assert_eq!(
        telefones(ze, ana).await?.0,
        "11987654321",
        "outra loja não muda o cliente"
    );
    Ok(())
}

// A mensagem do WhatsApp vinda de um número que não é o principal também é do cliente.
#[laravel::test]
async fn telefone_extra_acha_o_cliente_no_whatsapp(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let ana = criar_cliente(ze).await?;
    let mensagem = |id: &str| MensagemRecebida {
        id: id.into(),
        telefone: "5551998887766".into(),
        texto: "Oi".into(),
        nome: None,
    };
    registrar_mensagem(ze, "", mensagem("antes")).await?;

    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    salvar(
        &app,
        &vendedor,
        ana,
        json!({ "telefone": "11987654321", "telefone_2": "51998887766" }),
    )
    .await
    .assert_redirect_to(&format!("/clientes/{ana}"));
    registrar_mensagem(ze, "", mensagem("depois")).await?;

    let ligadas = em_loja(ze, async |tx| {
        db::query!(tx, "SELECT count(*) FROM mensagens_whatsapp WHERE cliente_id = {ana}")
            .scalar::<i64>()
            .await
    })
    .await?;
    assert_eq!(ligadas, Some(2), "a antiga liga ao salvar, a nova chega ligada");

    // Excluir os dados (LGPD) apaga também os outros números.
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    app.delete(&format!("/clientes/{ana}"))
        .with_cookies_from(&dono)
        .await
        .assert_redirect_to("/clientes");
    let restantes = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "SELECT cardinality(telefones_extras) FROM clientes WHERE id = {ana}"
        )
        .scalar::<i32>()
        .await
    })
    .await?;
    assert_eq!(restantes, Some(0));
    Ok(())
}

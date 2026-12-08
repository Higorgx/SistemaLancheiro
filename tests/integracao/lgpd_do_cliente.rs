// H50: exportar e excluir os dados do cliente com rastreio (RNF-10, RF-25). Só o Proprietário (D-44).

use crate::comum;

use app::seeders::SENHA_DEMONSTRACAO;
use app::tenant::{em_loja, na_plataforma};
use laravel::db;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;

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

/// Cliente com documento e dois endereços.
async fn cliente_completo(loja: i64) -> laravel::Result<i64> {
    em_loja(loja, async |tx| {
        let id = db::query!(
            tx,
            "INSERT INTO clientes (tenant_id, nome, telefone, documento, created_at, updated_at)
             VALUES ({loja}, 'Ana Paula', '11987654321', '52998224725', now(), now()) RETURNING id"
        )
        .scalar::<i64>()
        .await?
        .expect("cliente");
        db::query!(
            tx,
            "INSERT INTO enderecos_de_cliente (tenant_id, cliente_id, logradouro, numero, bairro, cidade, referencia,
                                              created_at, updated_at)
             VALUES ({loja}, {id}, 'Rua das Flores', '120', 'Centro', 'Porto Alegre', 'Portão azul', now(), now()),
                    ({loja}, {id}, 'Av. Ipiranga', 's/n', 'Azenha', 'Porto Alegre', NULL, now(), now())"
        )
        .insert()
        .await?;
        Ok(id)
    })
    .await
}

async fn auditorias(loja: i64) -> laravel::Result<Vec<(String, String)>> {
    em_loja(loja, async |tx| {
        db::query!(tx, "SELECT acao, motivo FROM auditorias ORDER BY id")
            .select_as::<(String, String)>()
            .await
    })
    .await
}

// CA1: o Proprietário exporta os dados do cliente em JSON (cadastro, endereços e compras); a
// exportação fica na auditoria; Gerente e Vendedor recebem 403; cliente de outra loja, 404.
#[laravel::test]
async fn proprietario_exporta_os_dados_do_cliente_em_json(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let centro = loja("Hamburgueria Centro").await?;
    let ana = cliente_completo(ze).await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let venda = comum::vender(
        &app,
        &vendedor,
        ze,
        "0195f4a0-0000-7000-8000-0000000005a1",
        "A1B2-0001",
        Some(ana),
    )
    .await;
    assert_eq!(venda["estado"], "confirmado");

    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    let resposta = app
        .get(&format!("/clientes/{ana}/exportacao"))
        .with_cookies_from(&dono)
        .await;
    resposta.assert_ok().assert_download(&format!("cliente-{ana}.json"));
    let dados: Value = serde_json::from_str(&resposta.text())?;
    assert_eq!(dados["cliente"]["nome"], "Ana Paula");
    assert_eq!(dados["cliente"]["telefone"], "11987654321");
    assert_eq!(dados["cliente"]["documento"], "52998224725");
    assert_eq!(dados["enderecos"].as_array().unwrap().len(), 2);
    assert_eq!(dados["enderecos"][0]["referencia"], "Portão azul");
    assert_eq!(dados["compras"][0]["numero"], "A1B2-0001");
    assert_eq!(dados["compras"][0]["total_centavos"], 700);
    assert_eq!(dados["compras"][0]["itens"][0]["nome"], "Refrigerante lata");
    assert!(dados["exportado_em"].is_string());
    let registro = auditorias(ze).await?;
    assert_eq!(registro.len(), 1);
    assert_eq!(registro[0].0, "cliente_dados_exportados");
    assert!(!registro[0].1.contains("Ana"), "a auditoria não guarda o dado pessoal");

    for email in ["gerente@lancheriadoze.test", "vendedor@lancheriadoze.test"] {
        let pessoa = entrar(&app, email).await;
        app.get(&format!("/clientes/{ana}/exportacao"))
            .with_cookies_from(&pessoa)
            .await
            .assert_forbidden();
    }
    let dono_do_centro = entrar(&app, "proprietario@hamburgueriacentro.test").await;
    app.get(&format!("/clientes/{ana}/exportacao"))
        .with_cookies_from(&dono_do_centro)
        .await
        .assert_not_found();
    assert_eq!(auditorias(ze).await?.len(), 1);
    assert_eq!(auditorias(centro).await?, vec![]);

    app.get(&format!("/clientes/{ana}"))
        .with_cookies_from(&dono)
        .await
        .assert_inertia()
        .equals("pode_gerir_dados", true);
    app.get(&format!("/clientes/{ana}"))
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .equals("pode_gerir_dados", false);
    Ok(())
}

// CA2: a exclusão anonimiza nome, telefone, documento e endereços, mantém as vendas e registra a
// ação na auditoria; só o Proprietário exclui; excluir de novo responde 404.
#[laravel::test]
async fn exclusao_anonimiza_mantem_as_vendas_e_fica_na_auditoria(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let ana = cliente_completo(ze).await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    assert_eq!(
        comum::vender(
            &app,
            &vendedor,
            ze,
            "0195f4a0-0000-7000-8000-0000000005b1",
            "A1B2-0002",
            Some(ana)
        )
        .await["estado"],
        "confirmado"
    );

    for email in ["gerente@lancheriadoze.test", "vendedor@lancheriadoze.test"] {
        let pessoa = entrar(&app, email).await;
        app.delete(&format!("/clientes/{ana}"))
            .with_cookies_from(&pessoa)
            .await
            .assert_forbidden();
    }
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    app.delete(&format!("/clientes/{ana}"))
        .with_cookies_from(&dono)
        .await
        .assert_redirect_to("/clientes");

    let (nome, telefone, documento, anonimizado, enderecos, vendas) = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "SELECT c.nome, c.telefone, c.documento, c.anonimizado_em IS NOT NULL,
                    (SELECT count(*) FROM enderecos_de_cliente e WHERE e.cliente_id = c.id),
                    (SELECT count(*) FROM vendas v WHERE v.cliente_id = c.id)
             FROM clientes c WHERE c.id = {ana}"
        )
        .select_as::<(String, Option<String>, Option<String>, bool, i64, i64)>()
        .await
    })
    .await?
    .remove(0);
    assert_eq!(nome, "Cliente excluído");
    assert_eq!((telefone, documento), (None, None));
    assert!(anonimizado);
    assert_eq!(enderecos, 0, "os endereços somem");
    assert_eq!(vendas, 1, "a venda continua para a obrigação fiscal");

    let registro = auditorias(ze).await?;
    assert_eq!(registro.len(), 1);
    assert_eq!(registro[0].0, "cliente_dados_excluidos");
    for pessoal in ["Ana", "11987654321", "52998224725", "Flores"] {
        assert!(!registro[0].1.contains(pessoal), "a auditoria não guarda {pessoal}");
    }
    let quem = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "SELECT u.email FROM auditorias a JOIN users u ON u.id = a.usuario_id"
        )
        .scalar::<String>()
        .await
    })
    .await?;
    assert_eq!(quem.as_deref(), Some("proprietario@lancheriadoze.test"));

    // O cliente excluído some das telas e do PDV; excluir de novo não acha nada.
    app.get("/clientes")
        .with_cookies_from(&dono)
        .await
        .assert_inertia()
        .has_count("clientes", 0);
    app.get("/pdv")
        .with_cookies_from(&dono)
        .await
        .assert_inertia()
        .has_count("clientes", 0);
    app.get(&format!("/clientes/{ana}"))
        .with_cookies_from(&dono)
        .await
        .assert_not_found();
    app.delete(&format!("/clientes/{ana}"))
        .with_cookies_from(&dono)
        .await
        .assert_not_found();
    assert_eq!(auditorias(ze).await?.len(), 1);
    Ok(())
}

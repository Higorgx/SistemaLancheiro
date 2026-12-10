// H47: cadastro de cliente com telefone e CPF/CNPJ validados (RF-25 CA1, CA2 e erro).

use crate::comum;

use app::seeders::SENHA_DEMONSTRACAO;
use app::tenant::{em_loja, na_plataforma};
use laravel::db;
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

async fn clientes(loja: i64) -> laravel::Result<Vec<(String, String, Option<String>)>> {
    em_loja(loja, async |tx| {
        db::query!(tx, "SELECT nome, telefone, documento FROM clientes ORDER BY nome")
            .select_as::<(String, String, Option<String>)>()
            .await
    })
    .await
}

async fn cadastrar(app: &Application, sessao: &TestResponse, dados: serde_json::Value) -> TestResponse {
    app.post("/clientes")
        .with_cookies_from(sessao)
        .header("referer", "/clientes")
        .json(&dados)
        .await
}

// CA1: nome e telefone obrigatórios; CPF ou CNPJ opcional; com máscara, fica guardado só o número.
#[laravel::test]
async fn cliente_tem_nome_e_telefone_e_documento_opcional(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = loja_do_ze().await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test", SENHA_DEMONSTRACAO).await;

    cadastrar(
        &app,
        &vendedor,
        json!({ "nome": " Ana Paula ", "telefone": "(11) 98765-4321" }),
    )
    .await
    .assert_redirect_to("/clientes");
    cadastrar(
        &app,
        &vendedor,
        json!({ "nome": "Bruno", "telefone": "51 3333-4444", "documento": "529.982.247-25" }),
    )
    .await
    .assert_redirect_to("/clientes");
    cadastrar(
        &app,
        &vendedor,
        json!({ "nome": "Casa do Pão", "telefone": "11987654321", "documento": "11.222.333/0001-81" }),
    )
    .await
    .assert_redirect_to("/clientes");
    assert_eq!(
        clientes(loja).await?,
        vec![
            ("Ana Paula".into(), "11987654321".into(), None),
            ("Bruno".into(), "5133334444".into(), Some("52998224725".into())),
            (
                "Casa do Pão".into(),
                "11987654321".into(),
                Some("11222333000181".into())
            ),
        ]
    );

    cadastrar(&app, &vendedor, json!({ "nome": "", "telefone": "" }))
        .await
        .assert_invalid_messages(&[("nome", "Informe o nome."), ("telefone", "Informe o telefone com DDD.")]);
    app.get("/clientes")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .component("Clientes/Index")
        .has_count("clientes", 3)
        .equals("clientes.0.nome", "Ana Paula")
        .equals("clientes.1.documento", "52998224725");
    Ok(())
}

// CA2 e erro: telefone, CPF ou CNPJ inválido impede salvar e mostra o erro no campo.
#[laravel::test]
async fn dado_invalido_impede_salvar_com_erro_no_campo(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = loja_do_ze().await?;
    let gerente = entrar(&app, "gerente@lancheriadoze.test", SENHA_DEMONSTRACAO).await;

    for telefone in ["98765-4321", "(11) 88765-4321", "(01) 3333-4444", "11 9876-543a"] {
        cadastrar(&app, &gerente, json!({ "nome": "Ana", "telefone": telefone }))
            .await
            .assert_invalid_messages(&[(
                "telefone",
                "Telefone inválido: use o DDD e o número, como (11) 98765-4321.",
            )]);
    }
    for documento in ["529.982.247-24", "111.111.111-11", "11.222.333/0001-80", "12345"] {
        cadastrar(
            &app,
            &gerente,
            json!({ "nome": "Ana", "telefone": "(11) 98765-4321", "documento": documento }),
        )
        .await
        .assert_invalid_messages(&[("documento", "CPF ou CNPJ inválido: confira os números.")]);
    }
    assert_eq!(clientes(loja).await?, vec![], "nada é salvo com dado inválido");
    Ok(())
}

// H116: o cadastro rápido do PDV leva o endereço junto, na mesma transação, e volta para o PDV.
// Endereço incompleto não salva nem o cliente.
#[laravel::test]
async fn cliente_do_pdv_chega_com_o_endereco(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = loja_do_ze().await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test", SENHA_DEMONSTRACAO).await;
    let pelo_pdv = |dados: serde_json::Value| {
        app.post("/clientes")
            .with_cookies_from(&vendedor)
            .header("referer", "/pdv")
            .json(&dados)
    };

    pelo_pdv(json!({
        "nome": "Elisa Rocha",
        "telefone": "(51) 98765-4321",
        "endereco": { "logradouro": "Rua das Flores", "numero": "120", "bairro": "", "cidade": "Porto Alegre" },
    }))
    .await
    .assert_invalid(&["endereco.bairro"]);
    assert_eq!(clientes(loja).await?, vec![], "endereço incompleto não salva o cliente");

    pelo_pdv(json!({
        "nome": "Elisa Rocha",
        "telefone": "(51) 98765-4321",
        "endereco": { "logradouro": "Rua das Flores", "numero": "120", "bairro": "Centro", "cidade": "Porto Alegre" },
    }))
    .await
    .assert_redirect_to("/pdv");
    let endereco = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT c.telefone, e.logradouro, e.bairro FROM clientes c
             JOIN enderecos_de_cliente e ON e.cliente_id = c.id WHERE c.nome = 'Elisa Rocha'"
        )
        .select_as::<(String, String, String)>()
        .await
    })
    .await?;
    assert_eq!(
        endereco,
        [(
            "51987654321".to_string(),
            "Rua das Flores".to_string(),
            "Centro".to_string()
        )]
    );
    Ok(())
}

// Perfis do RF-25: Proprietário, Gerente e Vendedor; o contador recebe 403 e não vê os clientes.
#[laravel::test]
async fn contador_nao_ve_nem_cadastra_cliente(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = loja_do_ze().await?;
    let contador = comum::criar_usuario_com_senha("Carla Contadora", "contadora@lancheriadoze.test").await?;
    let contador_id = contador.id as i64;
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "INSERT INTO vinculos_loja_usuario (tenant_id, usuario_id, perfil_id, created_at, updated_at)
             VALUES ({loja}, {contador_id}, (SELECT id FROM perfis WHERE chave = 'contador'), now(), now())"
        )
        .insert()
        .await?;
        Ok(())
    })
    .await?;
    let sessao = entrar(&app, "contadora@lancheriadoze.test", "senha-forte-123").await;
    app.get("/clientes").with_cookies_from(&sessao).await.assert_forbidden();
    cadastrar(&app, &sessao, json!({ "nome": "Ana", "telefone": "(11) 98765-4321" }))
        .await
        .assert_forbidden();

    for email in ["proprietario@lancheriadoze.test", "gerente@lancheriadoze.test"] {
        let pessoa = entrar(&app, email, SENHA_DEMONSTRACAO).await;
        app.get("/clientes").with_cookies_from(&pessoa).await.assert_ok();
    }
    assert_eq!(clientes(loja).await?, vec![]);
    Ok(())
}

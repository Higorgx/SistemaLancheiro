// H49: cliente na venda e histórico (RF-25 CA4 e CA5, RN-10). A venda chega pelo evento
// `venda_criada`, do PDV na hora ou da fila do aparelho depois (mesmo caminho).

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

/// Envia uma venda de um refrigerante (R$ 7,00) com o cliente informado e devolve o resultado.
async fn vender(
    app: &Application,
    sessao: &TestResponse,
    loja: i64,
    uuid: &str,
    numero: &str,
    cliente: Option<i64>,
) -> Value {
    let catalogo: Value = {
        let resposta = app.get("/sync/catalogo").with_cookies_from(sessao).await;
        resposta.assert_ok();
        resposta.json()
    };
    let refri = catalogo["produtos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|produto| produto["nome"] == "Refrigerante lata")
        .and_then(|produto| produto["id"].as_i64())
        .unwrap();
    let evento = json!({
        "id": uuid,
        "loja": loja,
        "tipo": "venda_criada",
        "aparelho": "A1B2",
        "sequencia": 1,
        "criado_em": "2026-12-08T12:00:00-03:00",
        "dados": {
            "numero": numero,
            "catalogo_versao": catalogo["versao"],
            "total_centavos": 700,
            "itens": [{ "produto_id": refri, "quantidade": 1, "preco_centavos": 700 }],
            "cliente_id": cliente,
        },
    });
    let resposta = app
        .post("/sync/eventos")
        .with_cookies_from(sessao)
        .json(&json!({ "eventos": [evento] }))
        .await;
    resposta.assert_ok();
    resposta.json()[0].clone()
}

async fn clientes_das_vendas(loja: i64) -> laravel::Result<Vec<(String, Option<i64>)>> {
    em_loja(loja, async |tx| {
        db::query!(tx, "SELECT numero, cliente_id FROM vendas ORDER BY id")
            .select_as::<(String, Option<i64>)>()
            .await
    })
    .await
}

// CA1: a venda registra o cliente vinculado; o PDV recebe os clientes da loja para escolher; cliente
// de outra loja rejeita a venda com motivo, sem gravar nada.
#[laravel::test]
async fn venda_registra_o_cliente_vinculado(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let centro = loja("Hamburgueria Centro").await?;
    let ana = criar_cliente(ze, "Ana Paula").await?;
    let de_fora = criar_cliente(centro, "Cliente do Centro").await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;

    app.get("/pdv")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .component("PDV/Index")
        .has_count("clientes", 1)
        .equals("clientes.0.nome", "Ana Paula")
        .equals("clientes.0.telefone", "11987654321");

    let com_cliente = vender(
        &app,
        &vendedor,
        ze,
        "0195f4a0-0000-7000-8000-0000000004a1",
        "A1B2-0001",
        Some(ana),
    )
    .await;
    assert_eq!(com_cliente["estado"], "confirmado", "{com_cliente}");
    let sem_cliente = vender(
        &app,
        &vendedor,
        ze,
        "0195f4a0-0000-7000-8000-0000000004a2",
        "A1B2-0002",
        None,
    )
    .await;
    assert_eq!(sem_cliente["estado"], "confirmado", "{sem_cliente}");
    let outra_loja = vender(
        &app,
        &vendedor,
        ze,
        "0195f4a0-0000-7000-8000-0000000004a3",
        "A1B2-0003",
        Some(de_fora),
    )
    .await;
    assert_eq!(outra_loja["estado"], "rejeitado", "{outra_loja}");
    assert_eq!(outra_loja["motivo"], "Cliente não encontrado nesta loja.");

    assert_eq!(
        clientes_das_vendas(ze).await?,
        vec![("A1B2-0001".to_string(), Some(ana)), ("A1B2-0002".to_string(), None)]
    );
    Ok(())
}

// CA2: o histórico do cliente lista as compras só com número, data e total, sem nada de fiado
// (saldo, prazo, situação de pagamento), porque fiado fica fora do MVP (RN-10).
#[laravel::test]
async fn historico_lista_compras_sem_indicacao_de_fiado(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let ana = criar_cliente(ze, "Ana Paula").await?;
    let outro = criar_cliente(ze, "Bruno").await?;
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    for (uuid, numero, cliente) in [
        ("0195f4a0-0000-7000-8000-0000000004b1", "A1B2-0011", ana),
        ("0195f4a0-0000-7000-8000-0000000004b2", "A1B2-0012", outro),
        ("0195f4a0-0000-7000-8000-0000000004b3", "A1B2-0013", ana),
    ] {
        assert_eq!(
            vender(&app, &dono, ze, uuid, numero, Some(cliente)).await["estado"],
            "confirmado"
        );
    }

    let resposta = app.get(&format!("/clientes/{ana}")).with_cookies_from(&dono).await;
    resposta
        .assert_inertia()
        .component("Clientes/Show")
        .has_count("compras", 2)
        .equals("compras.0.total_centavos", 700)
        .satisfies("compras", |compras: Vec<Value>| {
            let numeros: Vec<&str> = compras
                .iter()
                .map(|compra| compra["numero"].as_str().unwrap())
                .collect();
            numeros.contains(&"A1B2-0011") && numeros.contains(&"A1B2-0013")
        })
        .satisfies("compras.0", |compra: Value| {
            let mut campos: Vec<&str> = compra.as_object().unwrap().keys().map(String::as_str).collect();
            campos.sort();
            campos == ["criada_no_aparelho_em", "id", "numero", "total_centavos"]
        });
    let pagina = resposta.text().to_lowercase();
    for fiado in ["fiado", "saldo", "em aberto", "a receber", "devendo"] {
        assert!(!pagina.contains(fiado), "o histórico não indica fiado: achou {fiado:?}");
    }
    Ok(())
}

// CA3: o vendedor vê os clientes, mas o histórico mostra só as vendas que ele pode ver (as dele);
// quem vê todas as vendas vê todas as compras do cliente.
#[laravel::test]
async fn vendedor_ve_so_as_proprias_vendas_no_historico(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let ana = criar_cliente(ze, "Ana Paula").await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    assert_eq!(
        vender(
            &app,
            &vendedor,
            ze,
            "0195f4a0-0000-7000-8000-0000000004c1",
            "A1B2-0021",
            Some(ana)
        )
        .await["estado"],
        "confirmado"
    );
    assert_eq!(
        vender(
            &app,
            &gerente,
            ze,
            "0195f4a0-0000-7000-8000-0000000004c2",
            "C3D4-0001",
            Some(ana)
        )
        .await["estado"],
        "confirmado"
    );

    app.get("/clientes")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .has_count("clientes", 1);
    app.get(&format!("/clientes/{ana}"))
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .has_count("compras", 1)
        .equals("compras.0.numero", "A1B2-0021");
    for quem in [&gerente, &entrar(&app, "proprietario@lancheriadoze.test").await] {
        app.get(&format!("/clientes/{ana}"))
            .with_cookies_from(quem)
            .await
            .assert_inertia()
            .has_count("compras", 2);
    }
    Ok(())
}

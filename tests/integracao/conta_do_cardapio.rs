// D-124: conta do cliente no cardápio. Entra pelo celular; cadastro novo pede nome e CPF, um CPF por
// loja. O celular é confirmado pelo código que o cliente manda pelo WhatsApp para a loja; com o
// WhatsApp da loja fora, o código vai por e-mail e o e-mail passa a ser obrigatório.

use app::http::handlers::acessos_do_cardapio::CodigoDoCardapio;
use app::http::handlers::pedidos_do_whatsapp::CABECALHO_DA_ASSINATURA;
use app::servico_whatsapp::WhatsAppPorQrCode;
use app::tenant::{em_loja, na_plataforma};
use laravel::db;
use laravel::mail;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// Lancheria do Zé com o cardápio publicado e o WhatsApp por QR Code conectado ou não.
/// Devolve (loja, identificador público, segredo do webhook).
async fn ze(whatsapp_conectado: bool) -> laravel::Result<(i64, String, String)> {
    let (ze, public_id) = na_plataforma(async |tx| {
        db::query!(
            tx,
            "SELECT id, public_id::text FROM lojas WHERE nome = 'Lancheria do Zé'"
        )
        .select_as::<(i64, String)>()
        .await
    })
    .await?
    .remove(0);
    let estado = if whatsapp_conectado {
        "conectado"
    } else {
        "desconectado"
    };
    let segredo = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "UPDATE configuracoes_loja SET whatsapp_modo = 'qrcode', whatsapp_estado = {estado},
                    telefone = '5133334444', cardapio_publicado = true,
                    modulos = modulos || jsonb_build_object('whatsapp', true)
             RETURNING whatsapp_segredo"
        )
        .scalar::<String>()
        .await
    })
    .await?
    .unwrap();
    Ok((ze, public_id, segredo))
}

async fn mensagem(app: &Application, public_id: &str, segredo: &str, telefone: &str, texto: &str) {
    let corpo =
        json!({ "tipo": "mensagem", "id": format!("M{texto}"), "telefone": telefone, "texto": texto }).to_string();
    app.post(&format!("/webhooks/whatsapp/{public_id}"))
        .header("content-type", "application/json")
        .header(
            CABECALHO_DA_ASSINATURA,
            &WhatsAppPorQrCode::assinar(corpo.as_bytes(), segredo),
        )
        .body(corpo)
        .await
        .assert_ok();
}

async fn clientes_com_cpf(loja: i64, cpf: &str) -> laravel::Result<i64> {
    let cpf = cpf.to_string();
    Ok(em_loja(loja, async |tx| {
        db::query!(tx, "SELECT count(*) FROM clientes WHERE documento = {cpf}")
            .scalar::<i64>()
            .await
    })
    .await?
    .unwrap_or_default())
}

fn corpo(resposta: &TestResponse) -> Value {
    resposta.json()
}

// Cadastro novo pelo WhatsApp: sem nome e CPF pede o cadastro; CPF inválido não passa; o código que
// chega pelo WhatsApp confirma, a conta é criada e o cliente entra. CPF repetido não cria outra conta.
#[laravel::test]
async fn cria_a_conta_confirmando_o_celular_pelo_whatsapp(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, public_id, segredo) = ze(true).await?;
    let rota = format!("/cardapio/{public_id}/acesso");
    let sessao = app.get(&format!("/cardapio/{public_id}")).await;

    let sem_cadastro = app
        .post(&rota)
        .with_cookies_from(&sessao)
        .json(&json!({ "celular": "(51) 98888-1111" }))
        .await;
    sem_cadastro.assert_status(422);
    assert_eq!(corpo(&sem_cadastro)["cadastro"], json!(true));
    assert_eq!(corpo(&sem_cadastro)["email"], json!(false));
    app.post(&rota)
        .with_cookies_from(&sessao)
        .json(&json!({ "celular": "(51) 98888-1111", "nome": "Ana Lima", "cpf": "111.111.111-11" }))
        .await
        .assert_status(422);

    let pedido = app
        .post(&rota)
        .with_cookies_from(&sessao)
        .json(&json!({ "celular": "(51) 98888-1111", "nome": "Ana Lima", "cpf": "529.982.247-25" }))
        .await;
    pedido.assert_ok();
    let pedido = corpo(&pedido);
    assert_eq!(pedido["pelo"], json!("whatsapp"));
    let codigo = pedido["codigo"].as_str().unwrap().to_string();
    assert!(
        pedido["link"]
            .as_str()
            .unwrap()
            .starts_with("https://wa.me/555133334444?text=")
    );

    app.get(&rota)
        .with_cookies_from(&sessao)
        .await
        .assert_ok()
        .assert_json_path("esperando", json!(true));
    mensagem(
        &app,
        &public_id,
        &segredo,
        "5551977776666",
        &format!("Meu código: {codigo}"),
    )
    .await;
    app.get(&rota)
        .with_cookies_from(&sessao)
        .await
        .assert_json_path("esperando", json!(true));
    mensagem(
        &app,
        &public_id,
        &segredo,
        "5551988881111",
        &format!("Meu código do cardápio: {codigo}"),
    )
    .await;
    app.get(&rota)
        .with_cookies_from(&sessao)
        .await
        .assert_ok()
        .assert_json_path("cliente.nome", json!("Ana Lima"))
        .assert_json_path("cliente.telefone", json!("51988881111"));
    assert_eq!(clientes_com_cpf(ze, "52998224725").await?, 1);
    app.get(&format!("/cardapio/{public_id}"))
        .with_cookies_from(&sessao)
        .await
        .assert_inertia()
        .equals("cliente.nome", "Ana Lima");

    let outra = app.get(&format!("/cardapio/{public_id}")).await;
    let repetido = app
        .post(&rota)
        .with_cookies_from(&outra)
        .json(&json!({ "celular": "(51) 97777-2222", "nome": "Outra Pessoa", "cpf": "52998224725" }))
        .await;
    repetido.assert_status(422);
    assert!(
        corpo(&repetido)["motivo"]
            .as_str()
            .unwrap()
            .contains("CPF já tem cadastro")
    );
    assert_eq!(clientes_com_cpf(ze, "52998224725").await?, 1);
    Ok(())
}

// WhatsApp da loja fora: o cadastro exige o e-mail, o código vai por e-mail, errado não entra e o
// certo cria a conta.
#[laravel::test]
async fn com_o_whatsapp_fora_o_codigo_vai_por_email(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let fila = mail::fake();
    let (ze, public_id, _) = ze(false).await?;
    let rota = format!("/cardapio/{public_id}/acesso");
    let sessao = app.get(&format!("/cardapio/{public_id}")).await;

    let sem_email = app
        .post(&rota)
        .with_cookies_from(&sessao)
        .json(&json!({ "celular": "51988881111", "nome": "Ana Lima", "cpf": "52998224725" }))
        .await;
    sem_email.assert_status(422);
    assert_eq!(corpo(&sem_email)["email"], json!(true));

    app.post(&rota)
        .with_cookies_from(&sessao)
        .json(
            &json!({ "celular": "51988881111", "nome": "Ana Lima", "cpf": "52998224725",
                       "email": "ana@exemplo.test" }),
        )
        .await
        .assert_ok()
        .assert_json_path("pelo", json!("email"));
    fila.assert_queued_times::<CodigoDoCardapio>(1);
    let codigo = em_loja(ze, async |tx| {
        db::query!(tx, "SELECT codigo::text FROM acessos_do_cardapio")
            .scalar::<String>()
            .await
    })
    .await?
    .unwrap();
    let errado = if codigo == "000000" { "111111" } else { "000000" };

    app.put(&rota)
        .with_cookies_from(&sessao)
        .json(&json!({ "codigo": errado }))
        .await
        .assert_status(422);
    app.put(&rota)
        .with_cookies_from(&sessao)
        .json(&json!({ "codigo": codigo }))
        .await
        .assert_ok()
        .assert_json_path("cliente.nome", json!("Ana Lima"));
    assert_eq!(clientes_com_cpf(ze, "52998224725").await?, 1);
    Ok(())
}

// O pedido de quem entrou fica com o cliente da conta, guarda o endereço da entrega uma vez só e
// aparece em "Seus pedidos" para pedir de novo em qualquer aparelho.
#[laravel::test]
async fn pedido_com_conta_liga_o_cliente_e_salva_o_endereco(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, public_id, segredo) = ze(true).await?;
    let cliente = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "UPDATE configuracoes_loja SET regra_de_entrega = 'fixa', taxa_fixa_centavos = 500"
        )
        .update()
        .await?;
        db::query!(
            tx,
            "INSERT INTO clientes (tenant_id, nome, telefone, created_at, updated_at)
             VALUES ({ze}, 'Bruno Teixeira', '51988887777', now(), now()) RETURNING id"
        )
        .scalar::<i64>()
        .await
    })
    .await?
    .unwrap();
    let rota = format!("/cardapio/{public_id}/acesso");
    let sessao = app.get(&format!("/cardapio/{public_id}")).await;
    let versao = sessao
        .assert_inertia()
        .prop("catalogo.versao")
        .and_then(Value::as_i64)
        .unwrap();

    let acesso = app
        .post(&rota)
        .with_cookies_from(&sessao)
        .json(&json!({ "celular": "51988887777" }))
        .await;
    acesso.assert_ok();
    let codigo = corpo(&acesso)["codigo"].as_str().unwrap().to_string();
    mensagem(&app, &public_id, &segredo, "5551988887777", &codigo).await;
    app.get(&rota)
        .with_cookies_from(&sessao)
        .await
        .assert_json_path("cliente.nome", json!("Bruno Teixeira"));

    let (produto, preco) = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "SELECT id, preco_centavos::int8 FROM produtos WHERE nome = 'Refrigerante lata'"
        )
        .select_as::<(i64, i64)>()
        .await
    })
    .await?
    .remove(0);
    let pedido = json!({
        "catalogo_versao": versao,
        "total_centavos": preco,
        "itens": [{ "produto_id": produto, "quantidade": 1, "preco_centavos": preco, "opcoes": [] }],
        "tipo_de_entrega": "entrega",
        "endereco": { "nome": "Bruno", "telefone": "51988887777", "cep": "90010000", "logradouro": "Rua A",
                      "numero": "10", "bairro": "Centro", "cidade": "Porto Alegre", "referencia": "" },
        "taxa_centavos": 500,
        "pagamento": "cartao",
        "salvar_endereco": true,
    });
    for _ in 0..2 {
        app.post(&format!("/cardapio/{public_id}/pedidos"))
            .with_cookies_from(&sessao)
            .json(&pedido)
            .await
            .assert_redirect();
    }

    let (ligadas, enderecos) = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "SELECT (SELECT count(*) FROM vendas WHERE canal = 'cardapio' AND cliente_id = {cliente}),
                    (SELECT count(*) FROM enderecos_de_cliente WHERE cliente_id = {cliente} AND cep = '90010000')"
        )
        .select_as::<(i64, i64)>()
        .await
    })
    .await?
    .remove(0);
    assert_eq!((ligadas, enderecos), (2, 1));
    app.get(&format!("/cardapio/{public_id}"))
        .with_cookies_from(&sessao)
        .await
        .assert_inertia()
        .equals("cliente.enderecos.0.logradouro", "Rua A")
        .has_count("cliente.pedidos", 2)
        .equals("cliente.pedidos.0.itens.0.produto_id", produto)
        .equals("cliente.pedidos.0.itens.0.quantidade", 1);
    Ok(())
}

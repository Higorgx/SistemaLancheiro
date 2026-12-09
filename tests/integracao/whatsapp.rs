// H74: modos de WhatsApp (RF-17 CA1 a CA4). Desligado recusa pedido externo; manual lança no PDV
// com canal WhatsApp; link manda o cardápio e o pedido entra com canal WhatsApp; a integração
// assinada cria o pedido sozinha, e o que não vira venda fica pendente com o motivo.

use app::adapters::whatsapp::{ProvedorWhatsApp, WhatsAppFalso, WhatsAppPorQrCode};
use app::http::handlers::pedidos_do_whatsapp::CABECALHO_DA_ASSINATURA;
use app::seeders::SENHA_DEMONSTRACAO;
use app::tenant::{em_loja, na_plataforma};
use laravel::db;
use laravel::http::client;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn entrar(app: &Application, email: &str) -> TestResponse {
    app.post("/login")
        .form([("email", email), ("password", SENHA_DEMONSTRACAO)])
        .await
}

/// Lancheria do Zé com o módulo WhatsApp e o cardápio ligados, no modo dado. Devolve
/// (loja, identificador público, segredo do webhook).
async fn ze_no_modo(modo: &str) -> laravel::Result<(i64, String, String)> {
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
    let modo = modo.to_string();
    let segredo = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "UPDATE configuracoes_loja SET whatsapp_modo = {modo}, cardapio_publicado = true,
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

/// Id e preço do produto pelo nome.
async fn produto(loja: i64, nome: &str) -> laravel::Result<(i64, i64)> {
    let nome = nome.to_string();
    Ok(em_loja(loja, async |tx| {
        db::query!(tx, "SELECT id, preco_centavos FROM produtos WHERE nome = {nome}")
            .select_as::<(i64, i64)>()
            .await
    })
    .await?
    .remove(0))
}

async fn vendas_por_canal(loja: i64, canal: &str) -> laravel::Result<Vec<String>> {
    let canal = canal.to_string();
    Ok(em_loja(loja, async |tx| {
        db::query!(tx, "SELECT numero FROM vendas WHERE canal = {canal} ORDER BY id")
            .select_as::<(String,)>()
            .await
    })
    .await?
    .into_iter()
    .map(|(numero,)| numero)
    .collect())
}

async fn webhook(app: &Application, public_id: &str, corpo: &Value, segredo: &str) -> TestResponse {
    let corpo = corpo.to_string();
    app.post(&format!("/webhooks/whatsapp/{public_id}"))
        .header("content-type", "application/json")
        .header(
            CABECALHO_DA_ASSINATURA,
            &WhatsAppFalso::assinar(corpo.as_bytes(), segredo),
        )
        .body(corpo)
        .await
}

/// Venda do PDV pelo caminho do aparelho, com ou sem a marca de pedido do WhatsApp.
async fn venda_do_pdv(app: &Application, loja: i64, pelo_whatsapp: bool) -> String {
    let vendedor = entrar(app, "vendedor@lancheriadoze.test").await;
    let catalogo = app.get("/sync/catalogo").with_cookies_from(&vendedor).await.json();
    let refri = catalogo["produtos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|produto| produto["nome"] == "Refrigerante lata")
        .unwrap()
        .clone();
    let evento = json!({
        "id": "0195f4a0-0000-7000-8000-000000740001", "loja": loja, "tipo": "venda_criada", "aparelho": "A1B2",
        "sequencia": 1, "criado_em": "2026-12-09T12:00:00-03:00",
        "dados": {
            "numero": "A1B2-0001", "catalogo_versao": catalogo["versao"], "total_centavos": refri["preco_centavos"],
            "itens": [{ "produto_id": refri["id"], "quantidade": 1, "preco_centavos": refri["preco_centavos"] }],
            "pelo_whatsapp": pelo_whatsapp,
        },
    });
    let resposta = app
        .post("/sync/eventos")
        .with_cookies_from(&vendedor)
        .json(&json!({ "eventos": [evento] }))
        .await;
    resposta.assert_ok();
    resposta.json()[0]["estado"].as_str().unwrap().to_string()
}

// CA1: desligado recusa o webhook e o pedido marcado como WhatsApp no PDV.
#[laravel::test]
async fn modo_desligado_recusa_pedido_externo(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, public_id, segredo) = ze_no_modo("desligado").await?;
    let (refri, _) = produto(ze, "Refrigerante lata").await?;
    let pedido = json!({ "id": "wamid.1", "telefone": "5551987654321",
                         "itens": [{ "produto_id": refri, "quantidade": 1 }] });

    webhook(&app, &public_id, &pedido, &segredo).await.assert_forbidden();
    assert_eq!(venda_do_pdv(&app, ze, true).await, "rejeitado");
    assert!(vendas_por_canal(ze, "whatsapp").await?.is_empty());
    Ok(())
}

// Só o Proprietário muda o modo; o modo por QR Code não liga por aqui (H96).
#[laravel::test]
async fn so_o_proprietario_muda_o_modo(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    ze_no_modo("desligado").await?;
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    app.put("/whatsapp")
        .with_cookies_from(&gerente)
        .json(&json!({ "modo": "link" }))
        .await
        .assert_forbidden();

    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    app.put("/whatsapp")
        .with_cookies_from(&dono)
        .header("referer", "/whatsapp")
        .json(&json!({ "modo": "qrcode" }))
        .await
        .assert_invalid(&["modo"]);
    app.put("/whatsapp")
        .with_cookies_from(&dono)
        .json(&json!({ "modo": "link" }))
        .await
        .assert_redirect();
    app.get("/whatsapp")
        .with_cookies_from(&dono)
        .await
        .assert_inertia()
        .component("WhatsApp/Edit")
        .equals("modo", "link");
    Ok(())
}

// CA2: no modo manual o operador lança no PDV e a venda fica com canal WhatsApp.
#[laravel::test]
async fn modo_manual_lanca_no_pdv_com_canal_whatsapp(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, _, _) = ze_no_modo("manual").await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    app.get("/pdv")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .equals("whatsapp", true);

    assert_eq!(venda_do_pdv(&app, ze, true).await, "confirmado");
    assert_eq!(vendas_por_canal(ze, "whatsapp").await?, vec!["A1B2-0001"]);
    Ok(())
}

// CA3: mensagem pronta com o link do cardápio; o pedido que vem por ele entra com canal WhatsApp.
#[laravel::test]
async fn modo_link_manda_o_cardapio_e_o_pedido_entra_como_whatsapp(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, public_id, _) = ze_no_modo("link").await?;
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    let pagina = app.get("/whatsapp").with_cookies_from(&dono).await.assert_inertia();
    let mensagem = pagina.prop("mensagem").and_then(Value::as_str).unwrap().to_string();
    assert!(
        mensagem.contains(&format!("/cardapio/{public_id}?origem=whatsapp")),
        "{mensagem}"
    );

    let versao = app
        .get(&format!("/cardapio/{public_id}"))
        .await
        .assert_inertia()
        .prop("catalogo.versao")
        .and_then(Value::as_i64)
        .unwrap();
    let (refri, preco) = produto(ze, "Refrigerante lata").await?;
    app.post(&format!("/cardapio/{public_id}/pedidos"))
        .header("referer", &format!("/cardapio/{public_id}"))
        .json(&json!({
            "catalogo_versao": versao, "total_centavos": preco, "tipo_de_entrega": "retirada",
            "itens": [{ "produto_id": refri, "quantidade": 1, "preco_centavos": preco }],
            "origem": "whatsapp",
        }))
        .await
        .assert_redirect_contains(&format!("/cardapio/{public_id}/pedidos/"));
    assert_eq!(vendas_por_canal(ze, "whatsapp").await?, vec!["W1"]);
    assert!(vendas_por_canal(ze, "cardapio").await?.is_empty());
    Ok(())
}

// CA4: a integração assinada cria o pedido; repetir a mensagem não duplica; assinatura errada é
// recusada; o pedido que não vira venda fica pendente com o motivo, visível na tela.
#[laravel::test]
async fn integracao_cria_pedido_e_falha_fica_pendente(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, public_id, segredo) = ze_no_modo("api").await?;
    let (refri, _) = produto(ze, "Refrigerante lata").await?;
    let pedido = json!({ "id": "wamid.1", "telefone": "+55 51 98765-4321",
                         "itens": [{ "produto_id": refri, "quantidade": 2 }] });

    webhook(&app, &public_id, &pedido, "segredo-errado")
        .await
        .assert_status(401);

    for _ in 0..2 {
        webhook(&app, &public_id, &pedido, &segredo)
            .await
            .assert_status(201)
            .assert_json_path("numero", "W1");
    }
    assert_eq!(vendas_por_canal(ze, "whatsapp").await?, vec!["W1"]);

    // X-Salada tem opção obrigatória que a mensagem não trouxe: não vira venda.
    let (salada, _) = produto(ze, "X-Salada").await?;
    let incompleto = json!({ "id": "wamid.2", "telefone": "5551987654321",
                             "itens": [{ "produto_id": salada, "quantidade": 1 }] });
    webhook(&app, &public_id, &incompleto, &segredo)
        .await
        .assert_status(202)
        .assert_json_path("estado", "pendente");
    assert_eq!(vendas_por_canal(ze, "whatsapp").await?, vec!["W1"]);

    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    app.get("/whatsapp")
        .with_cookies_from(&dono)
        .await
        .assert_inertia()
        .has_count("pendentes", 1)
        .equals("pendentes.0.telefone", "5551987654321")
        .equals("pendentes.0.itens.0.nome", "X-Salada");
    Ok(())
}

async fn webhook_qrcode(app: &Application, public_id: &str, corpo: &Value, segredo: &str) -> TestResponse {
    let corpo = corpo.to_string();
    app.post(&format!("/webhooks/whatsapp/{public_id}"))
        .header("content-type", "application/json")
        .header(
            CABECALHO_DA_ASSINATURA,
            &WhatsAppPorQrCode::assinar(corpo.as_bytes(), segredo),
        )
        .body(corpo)
        .await
}

// H96 CA1 a CA3: no modo QR Code o webhook confere o HMAC do serviço; a mensagem fica ligada ao
// cliente pelo telefone, uma vez só, e aparece na tela de mensagens.
#[laravel::test]
async fn mensagem_do_servico_por_qr_code_aparece_ligada_ao_cliente(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, public_id, segredo) = ze_no_modo("qrcode").await?;
    let cliente = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "INSERT INTO clientes (tenant_id, nome, telefone, created_at, updated_at)
             VALUES ({ze}, 'Elisa Rocha', '51987654321', now(), now()) RETURNING id"
        )
        .scalar::<i64>()
        .await
    })
    .await?
    .unwrap();
    let mensagem = json!({ "tipo": "mensagem", "id": "ABC1", "telefone": "5551987654321",
                           "texto": "Quero um X-Salada" });

    // Assinatura do provedor da API oficial não vale no modo QR Code.
    webhook(&app, &public_id, &mensagem, &segredo).await.assert_status(401);
    for _ in 0..2 {
        webhook_qrcode(&app, &public_id, &mensagem, &segredo).await.assert_ok();
    }

    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    app.get("/whatsapp/mensagens")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .component("WhatsApp/Mensagens")
        .has_count("mensagens", 1)
        .equals("mensagens.0.texto", "Quero um X-Salada")
        .equals("mensagens.0.cliente.id", cliente);
    Ok(())
}

// H96 CA1: o modo QR Code usa a mesma interface de envio, falando com o serviço local.
#[laravel::test]
async fn modo_qr_code_envia_pelo_servico_local(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with("127.0.0.1:3456/*", json!({ "enviada": true }));
    async fn enviar(provedor: &impl ProvedorWhatsApp) -> laravel::Result<()> {
        provedor.enviar("5551987654321", "Seu pedido saiu.").await
    }
    enviar(&WhatsAppPorQrCode::da_loja(7)).await?;
    http.assert_sent(|request| {
        request.url() == "http://127.0.0.1:3456/lojas/7/mensagem"
            && request.header("x-lancheiro-segredo").is_some()
            && request.data()["texto"] == "Seu pedido saiu."
    });
    Ok(())
}

// H96 CA5: mensagem passa do prazo de retenção e sai; a recente fica.
#[laravel::test]
async fn mensagens_vencidas_sao_apagadas(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, _, _) = ze_no_modo("qrcode").await?;
    let prazo = app::whatsapp::RETENCAO_DE_MENSAGENS_DIAS;
    em_loja(ze, async |tx| {
        db::query!(
            tx,
            "INSERT INTO mensagens_whatsapp (tenant_id, mensagem_id, telefone, texto, recebida_em)
             VALUES ({ze}, 'velha', '5551987654321', 'Oi', now() - make_interval(days => {prazo}::int + 1)),
                    ({ze}, 'nova', '5551987654321', 'Oi', now() - make_interval(days => {prazo}::int - 1))"
        )
        .statement()
        .await
    })
    .await?;

    assert_eq!(app::whatsapp::apagar_mensagens_vencidas().await?, 1);
    let restantes = em_loja(ze, async |tx| {
        db::query!(tx, "SELECT mensagem_id FROM mensagens_whatsapp")
            .select_as::<(String,)>()
            .await
    })
    .await?;
    assert_eq!(restantes, vec![("nova".to_string(),)]);
    Ok(())
}

// H97 CA1 e CA2: só o Proprietário conecta, e só depois de aceitar o aviso; o aceite vai para a
// auditoria e a tela mostra o QR Code do serviço.
#[laravel::test]
async fn proprietario_conecta_por_qr_code_depois_do_aviso(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, _, _) = ze_no_modo("link").await?;
    let http = client::fake()
        .with(
            "127.0.0.1:3456/lojas/*/sessao",
            json!({ "estado": "qrcode", "qr": "QR-1" }),
        )
        .with(
            "127.0.0.1:3456/lojas/*/estado",
            json!({ "estado": "qrcode", "qr": "QR-2" }),
        );

    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    app.post("/whatsapp/conexao")
        .with_cookies_from(&gerente)
        .json(&json!({ "aceite": true }))
        .await
        .assert_forbidden();
    app.delete("/whatsapp/conexao")
        .with_cookies_from(&gerente)
        .await
        .assert_forbidden();

    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    app.post("/whatsapp/conexao")
        .with_cookies_from(&dono)
        .header("referer", "/whatsapp")
        .json(&json!({ "aceite": false }))
        .await
        .assert_invalid(&["aceite"]);
    http.assert_nothing_sent();

    app.post("/whatsapp/conexao")
        .with_cookies_from(&dono)
        .json(&json!({ "aceite": true }))
        .await
        .assert_redirect();
    http.assert_sent(|request| {
        request.url() == format!("http://127.0.0.1:3456/lojas/{ze}/sessao")
            && request.data()["webhook"]
                .as_str()
                .is_some_and(|webhook| webhook.contains("/webhooks/whatsapp/"))
    });
    let aceites = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "SELECT count(*) FROM auditorias WHERE acao = 'whatsapp_qrcode_aceite'"
        )
        .scalar::<i64>()
        .await
    })
    .await?;
    assert_eq!(aceites, Some(1));
    app.get("/whatsapp")
        .with_cookies_from(&dono)
        .await
        .assert_inertia()
        .equals("modo", "qrcode")
        .equals("estado", "qrcode")
        .equals("qr", "QR-2");
    Ok(())
}

// H97 CA3 e CA4: a queda chega pelo webhook, o trilho avisa e a venda segue; o Proprietário
// desconecta quando quiser.
#[laravel::test]
async fn queda_do_qr_code_avisa_e_nao_trava_pedido(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, public_id, segredo) = ze_no_modo("qrcode").await?;
    let http = client::fake();
    webhook_qrcode(
        &app,
        &public_id,
        &json!({ "tipo": "estado", "estado": "desconectado" }),
        &segredo,
    )
    .await
    .assert_ok();

    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    app.get("/pdv")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .equals("auth.whatsapp", "desconectado");
    assert_eq!(venda_do_pdv(&app, ze, true).await, "confirmado");

    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    app.delete("/whatsapp/conexao")
        .with_cookies_from(&dono)
        .await
        .assert_redirect();
    http.assert_sent(|request| {
        request.method() == laravel::http::Method::DELETE
            && request.url() == format!("http://127.0.0.1:3456/lojas/{ze}/sessao")
    });
    app.get("/pdv")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .equals("auth.whatsapp", serde_json::Value::Null);
    Ok(())
}

// H74: modos de WhatsApp (RF-17 CA1 a CA4). Desligado recusa pedido externo; manual lança no PDV
// com canal WhatsApp; link manda o cardápio e o pedido entra com canal WhatsApp; a integração
// assinada cria o pedido sozinha, e o que não vira venda fica pendente com o motivo.

use app::adapters::whatsapp::{ProvedorWhatsApp, WhatsAppFalso};
use app::http::handlers::pedidos_do_whatsapp::CABECALHO_DA_ASSINATURA;
use app::seeders::SENHA_DEMONSTRACAO;
use app::servico_whatsapp::WhatsAppPorQrCode;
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
            "origem": "whatsapp", "pagamento": "cartao",
        }))
        .await
        .assert_redirect_contains(&format!("/cardapio/{public_id}/pedidos/"));
    assert_eq!(vendas_por_canal(ze, "whatsapp").await?, vec!["W1"]);
    assert!(vendas_por_canal(ze, "cardapio").await?.is_empty());
    Ok(())
}

// D-127: o pedido solto da integração não vira venda nem pendente. Fica na conversa e o cliente
// recebe o link do cardápio, mesmo com a resposta automática desligada; o mesmo id não repete.
#[laravel::test]
async fn pedido_pela_integracao_recebe_o_link_do_cardapio(app: Application) -> laravel::Result<()> {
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
            .assert_status(202)
            .assert_json_path("estado", "cardapio");
    }
    assert!(vendas_por_canal(ze, "whatsapp").await?.is_empty());

    let enfileiradas = fila(ze).await?;
    assert_eq!(enfileiradas.len(), 1);
    assert_eq!(
        (enfileiradas[0].0.as_str(), enfileiradas[0].1.as_str()),
        ("5551987654321", "resposta")
    );
    assert!(
        enfileiradas[0]
            .2
            .ends_with(&format!("/cardapio/{public_id}?origem=whatsapp")),
        "{}",
        enfileiradas[0].2
    );
    let conversa = em_loja(ze, async |tx| {
        db::query!(tx, "SELECT texto FROM mensagens_whatsapp WHERE mensagem_id = 'wamid.1'")
            .scalar::<String>()
            .await
    })
    .await?;
    assert_eq!(conversa.as_deref(), Some("Pedido pela conversa: 2× Refrigerante lata"));

    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    app.get("/whatsapp")
        .with_cookies_from(&dono)
        .await
        .assert_inertia()
        .has_count("pendentes", 0);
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
        .has_count("conversas", 1)
        .has_count("conversas.0.mensagens", 1)
        .equals("conversas.0.mensagens.0.texto", "Quero um X-Salada")
        .equals("conversas.0.cliente.id", cliente);
    Ok(())
}

// H105 CA1 a CA3: as mensagens ficam agrupadas por número, com o nome do perfil e as respostas da
// loja; salvar o número como cliente liga as mensagens antigas e volta para a conversa.
#[laravel::test]
async fn conversas_por_numero_e_salvar_cliente_liga_as_mensagens(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, public_id, segredo) = ze_no_modo("qrcode").await?;
    let mensagens = [
        ("A1", "5551987654321", "Oi, tem X-Salada?", Some("Ana Paula")),
        ("B1", "5511912345678", "Vocês entregam?", None),
        ("A2", "5551987654321", "Quero dois", Some("Ana Paula")),
    ];
    for (id, telefone, texto, nome) in mensagens {
        let corpo = json!({ "tipo": "mensagem", "id": id, "telefone": telefone, "texto": texto, "nome": nome });
        webhook_qrcode(&app, &public_id, &corpo, &segredo).await.assert_ok();
        // Ordem de chegada distinta, para a conversa mais recente vir primeiro.
        let atraso = segundos_antes(id);
        em_loja(ze, async |tx| {
            db::query!(
                tx,
                "UPDATE mensagens_whatsapp SET recebida_em = recebida_em - make_interval(secs => {atraso})
                 WHERE mensagem_id = {id}"
            )
            .update()
            .await
        })
        .await?;
    }
    em_loja(ze, async |tx| {
        db::query!(
            tx,
            "INSERT INTO fila_whatsapp (tenant_id, telefone, texto, motivo, estado, valida_ate, enviada_em)
             VALUES ({ze}, '5551987654321', 'Temos sim!', 'resposta', 'enviada', now(), now() + interval '1 second')"
        )
        .insert()
        .await
    })
    .await?;

    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    app.get("/whatsapp/mensagens")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .has_count("conversas", 2)
        .equals("conversas.0.telefone", "5551987654321")
        .equals("conversas.0.recebidas", 2)
        .equals("conversas.0.nome_do_perfil", "Ana Paula")
        .equals("conversas.0.cliente", Value::Null)
        .has_count("conversas.0.mensagens", 3)
        .equals("conversas.0.mensagens.0.texto", "Oi, tem X-Salada?")
        .equals("conversas.0.mensagens.2.de", "loja")
        .equals("conversas.1.telefone", "5511912345678")
        .equals("conversas.1.nome_do_perfil", Value::Null);

    app.post("/clientes")
        .with_cookies_from(&vendedor)
        .header("referer", "/whatsapp/mensagens?telefone=5551987654321")
        .json(&json!({ "nome": "Ana Paula", "telefone": "5551987654321" }))
        .await
        .assert_redirect_to("/whatsapp/mensagens?telefone=5551987654321");
    let ligadas = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "SELECT count(*) FROM mensagens_whatsapp m JOIN clientes c ON c.id = m.cliente_id
             WHERE c.nome = 'Ana Paula' AND c.telefone = '51987654321'"
        )
        .scalar::<i64>()
        .await
    })
    .await?;
    assert_eq!(ligadas, Some(2));
    app.get("/whatsapp/mensagens")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .equals("conversas.0.cliente.nome", "Ana Paula")
        .equals("conversas.1.cliente", Value::Null);
    Ok(())
}

/// Segundos a tirar da chegada: A1 é a mais antiga, A2 a mais nova.
fn segundos_antes(id: &str) -> f64 {
    match id {
        "A1" => 30.0,
        "B1" => 20.0,
        _ => 0.0,
    }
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

async fn fila(loja: i64) -> laravel::Result<Vec<(String, String, String)>> {
    em_loja(loja, async |tx| {
        db::query!(tx, "SELECT telefone, motivo, texto FROM fila_whatsapp ORDER BY id")
            .select_as::<(String, String, String)>()
            .await
    })
    .await
}

/// Segundos até o próximo envio automático da loja.
async fn espera_do_proximo_envio(loja: i64) -> laravel::Result<f64> {
    Ok(em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT extract(epoch FROM whatsapp_proximo_envio_em - now())::float8 FROM configuracoes_loja"
        )
        .scalar::<f64>()
        .await
    })
    .await?
    .unwrap_or_default())
}

async fn liberar_envio(loja: i64) -> laravel::Result<()> {
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE configuracoes_loja SET whatsapp_proximo_envio_em = now() - interval '1 second'"
        )
        .update()
        .await
    })
    .await?;
    Ok(())
}

// H98 CA1: quem escreve recebe o link do cardápio, uma vez por período; desligada, ninguém recebe.
#[laravel::test]
async fn resposta_automatica_manda_o_link_uma_vez(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, public_id, segredo) = ze_no_modo("qrcode").await?;
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    app.put("/whatsapp/resposta")
        .with_cookies_from(&dono)
        .json(&json!({ "ligada": true, "texto": "Oi, {cliente}! Peça na {loja}:" }))
        .await
        .assert_redirect();

    for id in ["M1", "M2"] {
        let mensagem =
            json!({ "tipo": "mensagem", "id": id, "telefone": "5551987654321", "texto": "Oi", "nome": "Ana Souza" });
        webhook_qrcode(&app, &public_id, &mensagem, &segredo).await.assert_ok();
    }
    let enfileiradas = fila(ze).await?;
    assert_eq!(enfileiradas.len(), 1);
    assert_eq!(enfileiradas[0].0, "5551987654321");
    assert!(
        enfileiradas[0].2.starts_with("Oi, Ana! Peça na Lancheria do Zé: ")
            && enfileiradas[0]
                .2
                .ends_with(&format!("/cardapio/{public_id}?origem=whatsapp")),
        "{}",
        enfileiradas[0].2
    );

    app.put("/whatsapp/resposta")
        .with_cookies_from(&dono)
        .json(&json!({ "ligada": false }))
        .await
        .assert_redirect();
    let outra = json!({ "tipo": "mensagem", "id": "M3", "telefone": "5551911112222", "texto": "Oi" });
    webhook_qrcode(&app, &public_id, &outra, &segredo).await.assert_ok();
    assert_eq!(fila(ze).await?.len(), 1);
    Ok(())
}

// Loja fechada ou pausada: a resposta não convida a pedir; diz quando abre, o horário da semana e
// manda o cardápio só para ver (pedido do usuário, 2026-12-10).
#[laravel::test]
async fn resposta_automatica_com_a_loja_fechada_mostra_o_horario(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, public_id, segredo) = ze_no_modo("qrcode").await?;
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    app.put("/whatsapp/resposta")
        .with_cookies_from(&dono)
        .json(&json!({ "ligada": true, "texto": "Oi! Peça por aqui:" }))
        .await
        .assert_redirect();
    let link = format!("/cardapio/{public_id}?origem=whatsapp");
    let escrever = async |id: &str, telefone: &str| {
        let mensagem = json!({ "tipo": "mensagem", "id": id, "telefone": telefone, "texto": "Oi" });
        webhook_qrcode(&app, &public_id, &mensagem, &segredo).await.assert_ok();
        fila(ze).await.unwrap().last().unwrap().2.clone()
    };

    // Horário só daqui a três dias: fechada agora, com a semana na mensagem.
    em_loja(ze, async |tx| {
        db::query!(
            tx,
            "UPDATE configuracoes_loja SET abertura = 'automatica', pausado_ate = NULL,
                    horarios = jsonb_build_array(jsonb_build_object(
                        'dia', ((extract(dow FROM now() AT TIME ZONE 'America/Sao_Paulo')::int + 3) % 7),
                        'abre', '18:00', 'fecha', '23:00'))"
        )
        .update()
        .await
    })
    .await?;
    let fechada = escrever("F1", "5551900000001").await;
    assert!(
        fechada.starts_with("Olá! Estamos fechados agora. Abrimos "),
        "{fechada}"
    );
    assert!(
        fechada.contains(" às 18:00, mas você já pode olhar nosso cardápio: http")
            && fechada.contains(&format!("{link}\n\nHorário de funcionamento:\n")),
        "{fechada}"
    );
    assert!(
        fechada.ends_with(": 18:00 às 23:00") && !fechada.contains("Peça por aqui"),
        "{fechada}"
    );

    // Texto da loja: `{quando}` vira quando abre, e o link vem depois.
    em_loja(ze, async |tx| {
        db::query!(
            tx,
            "UPDATE configuracoes_loja
             SET whatsapp_resposta_fechada = 'Fechadinho! Voltamos {{quando}}. Espia o cardápio:'"
        )
        .update()
        .await
    })
    .await?;
    let propria = escrever("F4", "5551900000004").await;
    assert!(propria.starts_with("Fechadinho! Voltamos "), "{propria}");
    assert!(
        propria.contains(" às 18:00. Espia o cardápio: http")
            && propria.contains(&format!("{link}\n\nHorário de funcionamento:\n")),
        "{propria}"
    );

    // Pausada até retomar: a pausa usa sempre o texto padrão.
    em_loja(ze, async |tx| {
        db::query!(
            tx,
            "UPDATE configuracoes_loja SET horarios = '[]', pausado_ate = 'infinity'"
        )
        .update()
        .await
    })
    .await?;
    let pausada = escrever("F2", "5551900000002").await;
    assert!(
        pausada.starts_with("Olá! Os pedidos estão pausados agora, mas você já pode olhar nosso cardápio: ")
            && pausada.ends_with(&link),
        "{pausada}"
    );

    // Aberta: a resposta de sempre, com o convite da loja.
    em_loja(ze, async |tx| {
        db::query!(tx, "UPDATE configuracoes_loja SET pausado_ate = NULL")
            .update()
            .await
    })
    .await?;
    let aberta = escrever("F3", "5551900000003").await;
    assert!(
        aberta.starts_with("Oi! Peça por aqui: ") && aberta.ends_with(&link),
        "{aberta}"
    );
    Ok(())
}

// H98 CA2 e CA3: o aviso de status vai só para o telefone do próprio pedido, que chegou pelo
// WhatsApp; número que não escreveu não recebe nada, nem com o número de um pedido.
#[laravel::test]
async fn aviso_de_status_so_para_o_cliente_do_pedido(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, public_id, segredo) = ze_no_modo("api").await?;
    let (refri, _) = produto(ze, "Refrigerante lata").await?;
    let pedido = json!({ "id": "wamid.9", "telefone": "5551987654321",
                         "itens": [{ "produto_id": refri, "quantidade": 1 }] });
    // Quem escreveu recebe a resposta com o link (D-127).
    webhook(&app, &public_id, &pedido, &segredo).await.assert_status(202);
    let enfileiradas = fila(ze).await?;
    assert_eq!(enfileiradas.len(), 1);
    assert_eq!(
        (enfileiradas[0].0.as_str(), enfileiradas[0].1.as_str()),
        ("5551987654321", "resposta")
    );
    venda_do_pdv(&app, ze, true).await;

    let (estranho, de_outro_pedido) = em_loja(ze, async |tx| {
        let venda = db::query!(tx, "SELECT max(id) FROM vendas")
            .scalar::<i64>()
            .await?
            .unwrap();
        let estranho = app::whatsapp::enfileirar(tx, "5551900000000", "Promoção!", "resposta", None).await?;
        let de_outro = app::whatsapp::enfileirar(tx, "5551900000000", "Seu pedido", "status", Some(venda)).await?;
        Ok((estranho, de_outro))
    })
    .await?;
    assert!(!estranho && !de_outro_pedido);
    assert_eq!(fila(ze).await?.len(), 1);
    Ok(())
}

// Revisão da F11: o limite do webhook conta por loja; no modo QR Code todas as lojas chegam do
// mesmo IP (o serviço local), e uma loja no limite não bloqueia as outras.
#[laravel::test]
async fn limite_do_webhook_e_por_loja(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (_, ze, segredo) = ze_no_modo("api").await?;
    let centro = na_plataforma(async |tx| {
        db::query!(
            tx,
            "SELECT public_id::text FROM lojas WHERE nome = 'Hamburgueria Centro'"
        )
        .scalar::<String>()
        .await
    })
    .await?
    .unwrap();
    let corpo = json!({ "id": "wamid.x", "telefone": "5551987654321", "itens": [] });
    // A cota volta aos poucos (balde de fichas): insiste até a loja bater no limite.
    let mut barrada = false;
    for _ in 0..200 {
        if webhook(&app, &ze, &corpo, "segredo-errado").await.status() == 429 {
            barrada = true;
            break;
        }
    }
    assert!(barrada, "a loja passou do limite e não foi barrada");
    let outra = webhook(&app, &centro, &corpo, &segredo).await;
    // A outra loja tem a própria cota: a resposta é a dela (sem WhatsApp integrado, 403), não 429.
    assert_eq!(outra.status(), 403, "a outra loja tem a própria cota");
    Ok(())
}

// H98 CA3 e H149: o telefone digitado num pedido do cardápio, sozinho, não libera envio. Libera quem
// já tem histórico com a loja: uma conversa guardada (mesmo de mais de 24 horas) ou cliente
// cadastrado com outra compra. Na retirada, o celular é opcional e vale igual.
#[laravel::test]
async fn telefone_do_cardapio_sem_conversa_nao_recebe_aviso(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, public_id, _) = ze_no_modo("api").await?;
    em_loja(ze, async |tx| {
        db::query!(
            tx,
            "UPDATE configuracoes_loja SET regra_de_entrega = 'fixa', taxa_fixa_centavos = 500"
        )
        .update()
        .await
    })
    .await?;
    let (refri, preco) = produto(ze, "Refrigerante lata").await?;
    let pedir = async || {
        let versao = app
            .get(&format!("/cardapio/{public_id}"))
            .await
            .assert_inertia()
            .prop("catalogo.versao")
            .and_then(Value::as_i64)
            .unwrap();
        app.post(&format!("/cardapio/{public_id}/pedidos"))
            .header("referer", &format!("/cardapio/{public_id}"))
            .json(&json!({
                "catalogo_versao": versao, "total_centavos": preco, "tipo_de_entrega": "entrega",
                "endereco": { "nome": "Outra pessoa", "telefone": "(51) 90000-1111", "logradouro": "Rua A",
                              "numero": "1", "bairro": "Centro", "cidade": "Porto Alegre", "referencia": "" },
                "taxa_centavos": 500, "pagamento": "cartao",
                "itens": [{ "produto_id": refri, "quantidade": 1, "preco_centavos": preco }],
            }))
            .await
            .assert_redirect_contains(&format!("/cardapio/{public_id}/pedidos/"));
    };

    pedir().await;
    assert!(fila(ze).await?.is_empty(), "número que nunca escreveu não recebe");

    // Conversa de mais de 24 horas não libera o envio.
    em_loja(ze, async |tx| {
        db::query!(
            tx,
            "INSERT INTO mensagens_whatsapp (tenant_id, mensagem_id, telefone, texto, recebida_em)
             VALUES ({ze}, 'M-antiga', '5551900001111', 'Oi', now() - interval '25 hours')"
        )
        .insert()
        .await
    })
    .await?;
    pedir().await;
    let enfileiradas = fila(ze).await?;
    assert_eq!(
        enfileiradas.len(),
        1,
        "conversa guardada, mesmo antiga, libera o status (H149)"
    );
    assert_eq!(
        (enfileiradas[0].0.as_str(), enfileiradas[0].1.as_str()),
        ("5551900001111", "status")
    );

    // Retirada com celular: sem histórico, nada; cliente cadastrado com outra compra, recebe.
    let versao = app
        .get(&format!("/cardapio/{public_id}"))
        .await
        .assert_inertia()
        .prop("catalogo.versao")
        .and_then(Value::as_i64)
        .unwrap();
    let retirar = |celular: &str| {
        app.post(&format!("/cardapio/{public_id}/pedidos"))
            .header("referer", &format!("/cardapio/{public_id}"))
            .json(&json!({
                "catalogo_versao": versao, "total_centavos": preco, "tipo_de_entrega": "retirada",
                "celular": celular, "pagamento": "cartao",
                "itens": [{ "produto_id": refri, "quantidade": 1, "preco_centavos": preco }],
            }))
    };
    retirar("(51) 9999").await.assert_invalid(&["itens"]);
    retirar("(51) 98888-2222")
        .await
        .assert_redirect_contains(&format!("/cardapio/{public_id}/pedidos/"));
    assert_eq!(fila(ze).await?.len(), 1, "celular sem histórico não recebe");

    em_loja(ze, async |tx| {
        let cliente = db::query!(
            tx,
            "INSERT INTO clientes (tenant_id, nome, telefone, created_at, updated_at)
             VALUES ({ze}, 'Dona Maria', '51988882222', now(), now()) RETURNING id"
        )
        .scalar::<i64>()
        .await?;
        db::query!(
            tx,
            "UPDATE vendas SET cliente_id = {cliente}
             WHERE id = (SELECT min(id) FROM vendas WHERE canal = 'cardapio')"
        )
        .update()
        .await
    })
    .await?;
    retirar("(51) 98888-2222")
        .await
        .assert_redirect_contains(&format!("/cardapio/{public_id}/pedidos/"));
    let enfileiradas = fila(ze).await?;
    assert_eq!(enfileiradas.len(), 2, "cliente com compra anterior recebe");
    assert_eq!(enfileiradas[1].0, "5551988882222");
    Ok(())
}

// H98 CA4 e CA5: intervalo entre envios e limite por minuto; serviço fora do ar mantém na fila;
// vencida não sai.
#[laravel::test]
async fn fila_respeita_intervalo_limite_e_validade(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, _, _) = ze_no_modo("qrcode").await?;
    em_loja(ze, async |tx| {
        db::query!(
            tx,
            "INSERT INTO mensagens_whatsapp (tenant_id, mensagem_id, telefone, texto, recebida_em)
             VALUES ({ze}, 'M1', '5551987654321', 'Oi', now())"
        )
        .statement()
        .await?;
        for texto in ["um", "dois", "tres"] {
            app::whatsapp::enfileirar(tx, "5551987654321", texto, "resposta", None).await?;
        }
        Ok(())
    })
    .await?;

    let fora = client::fake().with("127.0.0.1:3456/*", client::failed_connection());
    assert_eq!(app::whatsapp::enviar_da_fila(ze).await?, Some("falhou"));
    drop(fora);
    // Intervalo mínimo de 4 s e variável até 9 s: cada tentativa sorteia o seu.
    let mut esperas = vec![espera_do_proximo_envio(ze).await?];

    let http = client::fake().with("127.0.0.1:3456/*", json!({ "enviada": true }));
    // Logo depois de uma tentativa, o intervalo segura a próxima.
    assert_eq!(app::whatsapp::enviar_da_fila(ze).await?, None);
    liberar_envio(ze).await?;
    assert_eq!(app::whatsapp::enviar_da_fila(ze).await?, Some("enviada"));
    http.assert_sent(|request| request.data()["texto"] == "um");
    esperas.push(espera_do_proximo_envio(ze).await?);

    // Com o limite do minuto cheio, nada sai mesmo com o intervalo vencido.
    let limite = app::whatsapp::LIMITE_POR_MINUTO;
    em_loja(ze, async |tx| {
        db::query!(
            tx,
            "INSERT INTO fila_whatsapp (tenant_id, telefone, texto, motivo, estado, valida_ate, enviada_em)
             SELECT {ze}, '5551987654321', 'antiga', 'resposta', 'enviada', now(), now()
             FROM generate_series(1, {limite}::int)"
        )
        .statement()
        .await
    })
    .await?;
    liberar_envio(ze).await?;
    assert_eq!(app::whatsapp::enviar_da_fila(ze).await?, None);

    // Passado o minuto, "dois" venceu e não sai; "tres" sai.
    em_loja(ze, async |tx| {
        db::query!(
            tx,
            "UPDATE fila_whatsapp SET enviada_em = now() - interval '2 minutes' WHERE estado = 'enviada'"
        )
        .update()
        .await?;
        db::query!(
            tx,
            "UPDATE fila_whatsapp SET valida_ate = now() - interval '1 second' WHERE texto = 'dois'"
        )
        .update()
        .await
    })
    .await?;
    liberar_envio(ze).await?;
    assert_eq!(app::whatsapp::enviar_da_fila(ze).await?, Some("enviada"));
    http.assert_sent(|request| request.data()["texto"] == "tres");
    http.assert_not_sent(|request| request.data()["texto"] == "dois");
    esperas.push(espera_do_proximo_envio(ze).await?);
    assert!(
        esperas.iter().all(|espera| (3.5..=9.0).contains(espera)),
        "intervalo fora de 4 a 9 s: {esperas:?}"
    );
    assert!(
        esperas.windows(2).any(|par| (par[0] - par[1]).abs() > 0.01),
        "intervalo não variou: {esperas:?}"
    );
    let estados = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "SELECT texto, estado FROM fila_whatsapp WHERE texto <> 'antiga' ORDER BY id"
        )
        .select_as::<(String, String)>()
        .await
    })
    .await?;
    assert_eq!(
        estados,
        [("um", "enviada"), ("dois", "vencida"), ("tres", "enviada")]
            .map(|(texto, estado)| (texto.to_string(), estado.to_string()))
    );
    Ok(())
}

// H98 CA3: não existe rota nem operação de envio em massa, nem no backend nem no serviço; o envio
// passa só pela fila.
#[laravel::test]
async fn nao_existe_envio_em_massa(_app: Application) -> laravel::Result<()> {
    let raiz = env!("CARGO_MANIFEST_DIR");
    let ler = |caminho: &str| {
        std::fs::read_to_string(format!("{raiz}/{caminho}"))
            .unwrap()
            .to_lowercase()
    };
    let rotas = [
        "src/routes/web.rs",
        "src/routes/api.rs",
        "servicos/whatsapp/src/servidor.ts",
    ]
    .map(ler)
    .join("\n");
    for proibida in ["massa", "lote", "broadcast", "disparo", "campanha"] {
        assert!(!rotas.contains(proibida), "rota com \"{proibida}\"");
    }
    // O serviço só conhece estas três rotas por loja; "mensagem" leva um número de cada vez.
    assert!(rotas.contains(r"/(sessao|estado|mensagem)$/"));
    // Todo `src/`, com as subpastas: só a fila chama o envio de um provedor.
    let mut pastas = vec![std::path::PathBuf::from(format!("{raiz}/src"))];
    let mut chamadas = Vec::new();
    while let Some(pasta) = pastas.pop() {
        for caminho in std::fs::read_dir(pasta).unwrap().map(|entrada| entrada.unwrap().path()) {
            if caminho.is_dir() {
                pastas.push(caminho);
            } else if caminho.extension().is_some_and(|extensao| extensao == "rs")
                && std::fs::read_to_string(&caminho).unwrap().contains(".enviar(")
            {
                chamadas.push(caminho);
            }
        }
    }
    assert_eq!(
        chamadas,
        vec![std::path::PathBuf::from(format!("{raiz}/src/whatsapp.rs"))]
    );
    Ok(())
}

// H95 CA2: o serviço de WhatsApp só escuta no endereço local; nenhum outro `listen` no código dele.
#[laravel::test]
async fn servico_escuta_so_no_endereco_local(_app: Application) -> laravel::Result<()> {
    let pasta = format!("{}/servicos/whatsapp/src", env!("CARGO_MANIFEST_DIR"));
    let escutas: Vec<String> = std::fs::read_dir(pasta)
        .unwrap()
        .map(|entrada| std::fs::read_to_string(entrada.unwrap().path()).unwrap())
        .flat_map(|codigo| {
            codigo
                .lines()
                .filter(|linha| linha.contains(".listen("))
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .collect();
    assert_eq!(escutas.len(), 1, "{escutas:?}");
    assert!(escutas[0].contains(".listen(porta, '127.0.0.1'"), "{escutas:?}");
    Ok(())
}

// H119: o pedido pendente abre no PDV com os itens e o cliente do telefone; a venda que o lança o
// marca como lançado, ligado a ela, uma vez só: a segunda venda com o mesmo pendente não o muda.
#[laravel::test]
async fn pendente_lancado_no_pdv_uma_vez_so(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, _, _) = ze_no_modo("api").await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let catalogo: Value = app.get("/sync/catalogo").with_cookies_from(&vendedor).await.json();
    let refri = catalogo["produtos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|produto| produto["nome"] == "Refrigerante lata")
        .and_then(|produto| produto["id"].as_i64())
        .unwrap();
    let (pendente, ana) = em_loja(ze, async |tx| {
        let itens = json!([{ "produto_id": refri, "quantidade": 2 }]);
        let pendente = db::query!(
            tx,
            "INSERT INTO pedidos_whatsapp (tenant_id, mensagem_id, telefone, itens, estado, motivo, created_at, updated_at)
             VALUES ({ze}, 'msg-h119', '5551987654321', {itens}, 'pendente', 'Produto fora do catálogo.', now(), now())
             RETURNING id"
        )
        .scalar::<i64>()
        .await?;
        let ana = db::query!(
            tx,
            "INSERT INTO clientes (tenant_id, nome, telefone, created_at, updated_at)
             VALUES ({ze}, 'Ana Paula', '51987654321', now(), now()) RETURNING id"
        )
        .scalar::<i64>()
        .await?;
        Ok((pendente.unwrap(), ana.unwrap()))
    })
    .await?;

    app.get(&format!("/pdv?whatsapp={pendente}"))
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .equals("pedido_whatsapp.estado", "pendente")
        .equals("pedido_whatsapp.itens.0.produto_id", refri)
        .equals("pedido_whatsapp.itens.0.quantidade", 2)
        .equals("pedido_whatsapp.cliente_id", ana);

    let vender = async |uuid: &str, numero: &str| {
        let evento = json!({
            "id": uuid, "loja": ze, "tipo": "venda_criada", "aparelho": "A1B2", "sequencia": 1,
            "criado_em": "2026-12-09T12:00:00-03:00",
            "dados": {
                "numero": numero, "catalogo_versao": catalogo["versao"], "total_centavos": 1400,
                "itens": [{ "produto_id": refri, "quantidade": 2, "preco_centavos": 700 }],
                "cliente_id": ana, "pedido_whatsapp_id": pendente,
            },
        });
        let resposta = app
            .post("/sync/eventos")
            .with_cookies_from(&vendedor)
            .json(&json!({ "eventos": [evento] }))
            .await;
        resposta.assert_ok();
        resposta.json()[0]["estado"].clone()
    };
    assert_eq!(
        vender("0195f4a0-0000-7000-8000-0000000006a1", "A1B2-0051").await,
        "confirmado"
    );
    assert_eq!(
        vender("0195f4a0-0000-7000-8000-0000000006a2", "C3D4-0051").await,
        "confirmado"
    );

    let (estado, numero, canal) = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "SELECT p.estado, v.numero, v.canal FROM pedidos_whatsapp p JOIN vendas v ON v.id = p.venda_id
             WHERE p.id = {pendente}"
        )
        .select_as::<(String, String, String)>()
        .await
    })
    .await?
    .remove(0);
    assert_eq!(
        (estado.as_str(), numero.as_str(), canal.as_str()),
        ("lancado", "A1B2-0051", "whatsapp")
    );
    app.get(&format!("/pdv?whatsapp={pendente}"))
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .equals("pedido_whatsapp.estado", "lancado")
        .equals("pedido_whatsapp.venda", "A1B2-0051");
    let proprietario = entrar(&app, "proprietario@lancheriadoze.test").await;
    app.get("/whatsapp")
        .with_cookies_from(&proprietario)
        .await
        .assert_inertia()
        .has_count("pendentes", 0);
    Ok(())
}

// H64: publicar cardápio por link e QR (RF-15 CA1). O link usa o identificador público da loja e
// mostra só os produtos disponíveis dela; identificador inexistente ou cardápio fora do ar, 404.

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

/// Id e identificador público da loja.
async fn loja(nome: &str) -> laravel::Result<(i64, String)> {
    let nome = nome.to_string();
    Ok(na_plataforma(async move |tx| {
        db::query!(tx, "SELECT id, public_id::text FROM lojas WHERE nome = {nome}")
            .select_as::<(i64, String)>()
            .await
    })
    .await?
    .remove(0))
}

// CA1: gerente publica; o link e o QR usam o identificador público. Vendedor não publica.
#[laravel::test]
async fn gerente_publica_o_cardapio_pelo_link_da_loja(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (_, public_id) = loja("Lancheria do Zé").await?;

    app.get(&format!("/cardapio/{public_id}")).await.assert_not_found();

    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    app.put("/cardapio-digital")
        .with_cookies_from(&vendedor)
        .json(&json!({ "publicado": true }))
        .await
        .assert_forbidden();

    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    app.put("/cardapio-digital")
        .with_cookies_from(&gerente)
        .header("referer", "/cardapio-digital")
        .json(&json!({ "publicado": true }))
        .await
        .assert_redirect();
    let pagina = app
        .get("/cardapio-digital")
        .with_cookies_from(&gerente)
        .await
        .assert_inertia();
    pagina.component("CardapioDigital/Edit").equals("publicado", true);
    let link = pagina
        .prop("link")
        .and_then(|valor| valor.as_str())
        .unwrap()
        .to_string();
    assert!(link.ends_with(&format!("/cardapio/{public_id}")), "{link}");

    app.get(&format!("/cardapio/{public_id}"))
        .await
        .assert_inertia()
        .component("Cardapio/Show")
        .equals("loja", "Lancheria do Zé");

    app.put("/cardapio-digital")
        .with_cookies_from(&gerente)
        .json(&json!({ "publicado": false }))
        .await
        .assert_redirect();
    app.get(&format!("/cardapio/{public_id}")).await.assert_not_found();
    Ok(())
}

// CA2: só produtos disponíveis da própria loja; identificador inexistente responde 404.
#[laravel::test]
async fn cardapio_mostra_so_produtos_disponiveis_da_loja(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, public_id) = loja("Lancheria do Zé").await?;
    let (centro, _) = loja("Hamburgueria Centro").await?;
    let indisponivel = em_loja(ze, async |tx| {
        db::query!(tx, "UPDATE configuracoes_loja SET cardapio_publicado = true")
            .update()
            .await?;
        db::query!(
            tx,
            "UPDATE produtos SET disponivel = false WHERE id = (SELECT min(id) FROM produtos) RETURNING id"
        )
        .scalar::<i64>()
        .await
    })
    .await?
    .expect("produto");
    let da_outra = em_loja(centro, async |tx| {
        db::query!(tx, "SELECT id FROM produtos").select_as::<(i64,)>().await
    })
    .await?;

    let pagina = app.get(&format!("/cardapio/{public_id}")).await.assert_inertia();
    let produtos = pagina.prop("catalogo.produtos").cloned().unwrap();
    let ids: Vec<i64> = produtos
        .as_array()
        .unwrap()
        .iter()
        .map(|produto| produto["id"].as_i64().unwrap())
        .collect();
    assert!(!ids.is_empty());
    assert!(!ids.contains(&indisponivel));
    assert!(da_outra.iter().all(|(id,)| !ids.contains(id)));
    assert!(
        produtos
            .as_array()
            .unwrap()
            .iter()
            .all(|produto| produto["disponivel"] == true)
    );

    app.get("/cardapio/00000000-0000-0000-0000-000000000000")
        .await
        .assert_not_found();
    app.get("/cardapio/nao-e-uuid").await.assert_not_found();
    Ok(())
}

/// Publica o cardápio da Lancheria do Zé e devolve (loja, identificador público, versão do catálogo).
async fn ze_publicado(app: &Application) -> laravel::Result<(i64, String, i64)> {
    let (ze, public_id) = loja("Lancheria do Zé").await?;
    em_loja(ze, async |tx| {
        db::query!(tx, "UPDATE configuracoes_loja SET cardapio_publicado = true")
            .update()
            .await
    })
    .await?;
    let pagina = app.get(&format!("/cardapio/{public_id}")).await.assert_inertia();
    let versao = pagina.prop("catalogo.versao").and_then(|valor| valor.as_i64()).unwrap();
    Ok((ze, public_id, versao))
}

/// X-Salada com o id dele, o preço e a primeira opção do "Ponto da carne" (obrigatório).
async fn x_salada(loja: i64) -> laravel::Result<(i64, i64, i64)> {
    Ok(em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT p.id, p.preco_centavos, (SELECT min(o.id) FROM opcoes o WHERE o.grupo_id = g.id)
             FROM produtos p JOIN grupos_de_opcoes g ON g.produto_id = p.id AND g.nome = 'Ponto da carne'
             WHERE p.nome = 'X-Salada'"
        )
        .select_as::<(i64, i64, i64)>()
        .await
    })
    .await?
    .remove(0))
}

fn pedido(versao: i64, produto: i64, preco: i64, opcoes: &[i64]) -> serde_json::Value {
    json!({
        "catalogo_versao": versao,
        "total_centavos": preco,
        "itens": [{ "produto_id": produto, "quantidade": 1, "preco_centavos": preco,
                    "observacao": "sem cebola", "opcoes": opcoes }],
        "tipo_de_entrega": "retirada",
        "pagamento": "cartao",
    })
}

async fn vendas_do_cardapio(loja: i64) -> laravel::Result<i64> {
    Ok(em_loja(loja, async |tx| {
        db::query!(tx, "SELECT count(*) FROM vendas WHERE canal = 'cardapio'")
            .scalar::<i64>()
            .await
    })
    .await?
    .unwrap_or_default())
}

// H65 CA2 e CA3: opção obrigatória incompleta e produto indisponível não confirmam (servidor).
#[laravel::test]
async fn pedido_incompleto_ou_indisponivel_nao_confirma(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, public_id, versao) = ze_publicado(&app).await?;
    let (produto, preco, ponto) = x_salada(ze).await?;
    let rota = format!("/cardapio/{public_id}/pedidos");

    app.post(&rota)
        .header("referer", &format!("/cardapio/{public_id}"))
        .json(&pedido(versao, produto, preco, &[]))
        .await
        .assert_invalid(&["itens"])
        .assert_json_path_where("errors.itens.0", |erro: String| erro.contains("Ponto da carne"));

    em_loja(ze, async |tx| {
        db::query!(tx, "UPDATE produtos SET disponivel = false WHERE id = {produto}")
            .update()
            .await
    })
    .await?;
    // O pedido vai com a versão nova, que a página entrega, para a recusa vir da
    // indisponibilidade e não do catálogo desatualizado.
    let versao = app
        .get(&format!("/cardapio/{public_id}"))
        .await
        .assert_inertia()
        .prop("catalogo.versao")
        .and_then(|valor| valor.as_i64())
        .unwrap();
    app.post(&rota)
        .header("referer", &format!("/cardapio/{public_id}"))
        .json(&pedido(versao, produto, preco, &[ponto]))
        .await
        .assert_invalid(&["itens"])
        .assert_json_path_where("errors.itens.0", |erro: String| erro.contains("indisponível"));

    assert_eq!(vendas_do_cardapio(ze).await?, 0);
    Ok(())
}

// H66 CA1 e CA2: pedido confirmado vira venda com canal cardápio, comanda na cozinha e aviso.
#[laravel::test]
async fn pedido_confirmado_entra_no_fluxo_interno(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, public_id, versao) = ze_publicado(&app).await?;
    let (produto, preco, ponto) = x_salada(ze).await?;

    let resposta = app
        .post(&format!("/cardapio/{public_id}/pedidos"))
        .header("referer", &format!("/cardapio/{public_id}"))
        .json(&pedido(versao, produto, preco, &[ponto]))
        .await;
    resposta.assert_redirect_contains(&format!("/cardapio/{public_id}/pedidos/"));

    let (numero, canal, itens, comandas) = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "SELECT v.numero, v.canal,
                    (SELECT count(*) FROM itens_da_venda i WHERE i.venda_id = v.id),
                    (SELECT count(*) FROM documentos_impressao d
                      WHERE d.tipo = 'comanda_cozinha' AND d.conteudo LIKE '%' || v.numero || '%')
             FROM vendas v WHERE v.canal = 'cardapio'"
        )
        .select_as::<(String, String, i64, i64)>()
        .await
    })
    .await?
    .remove(0);
    assert_eq!((numero.as_str(), canal.as_str(), itens), ("C1", "cardapio", 1));
    assert!(comandas >= 1);

    let destino = resposta.header("location").unwrap().to_string();
    app.get(&destino)
        .await
        .assert_inertia()
        .component("Cardapio/Pedido")
        .equals("numero", "C1");

    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    app.get("/cozinha")
        .with_cookies_from(&gerente)
        .await
        .assert_inertia()
        .equals("pedidos.0.numero", "C1");
    Ok(())
}

// H66 CA3 e H147 CA2, CA3: limite de pedidos por IP e por loja (todos os clientes juntos), que o
// dono escolhe dentro da faixa.
#[laravel::test]
async fn criacao_do_pedido_tem_limite_por_ip_e_por_loja(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, public_id, versao) = ze_publicado(&app).await?;
    let (produto, preco, ponto) = x_salada(ze).await?;
    let rota = format!("/cardapio/{public_id}/pedidos");

    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    app.put("/cardapio-digital/limites")
        .with_cookies_from(&dono)
        .json(&json!({ "por_ip": 31, "por_loja": 9 }))
        .await
        .assert_invalid(&["por_ip", "por_loja"]);
    app.put("/cardapio-digital/limites")
        .with_cookies_from(&dono)
        .json(&json!({ "por_ip": 5, "por_loja": 10 }))
        .await
        .assert_redirect();
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    app.put("/cardapio-digital/limites")
        .with_cookies_from(&vendedor)
        .json(&json!({ "por_ip": 30, "por_loja": 120 }))
        .await
        .assert_forbidden();

    let por_loja = laravel::rate_limit::Limit::per_minute(10);
    for _ in 0..10 {
        laravel::rate_limit::hit(&format!("cardapio:{ze}"), por_loja).await?;
    }
    app.post(&rota)
        .json(&pedido(versao, produto, preco, &[ponto]))
        .await
        .assert_invalid(&["itens"]);
    assert_eq!(vendas_do_cardapio(ze).await?, 0);
    laravel::rate_limit::clear(&format!("cardapio:{ze}")).await?;

    // Pedido recusado pela conferência também conta: 5 do mesmo IP e o sexto espera.
    for _ in 0..5 {
        app.post(&rota).json(&pedido(versao, produto, preco, &[])).await;
    }
    app.post(&rota)
        .json(&pedido(versao, produto, preco, &[ponto]))
        .await
        .assert_invalid(&["itens"]);
    assert_eq!(vendas_do_cardapio(ze).await?, 0);
    Ok(())
}

// H147 CA1: o pedido sem login fica com a pessoa técnica "Cardápio online", que não entra no
// sistema nem aparece entre as pessoas da loja.
#[laravel::test]
async fn pedido_do_cardapio_fica_com_a_pessoa_cardapio_online(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, public_id, versao) = ze_publicado(&app).await?;
    let (produto, preco, ponto) = x_salada(ze).await?;
    // Revisão da F21: quem cadastra antes o e-mail que a pessoa técnica teria não vira vendedor da loja.
    let isca = format!("cardapio-online+{ze}@lancheiro.invalid");
    let intruso = na_plataforma(async |tx| {
        db::query!(
            tx,
            "INSERT INTO users (name, email, password, created_at, updated_at)
             VALUES ('Intruso', {isca}, 'x', now(), now()) RETURNING id"
        )
        .scalar::<i64>()
        .await
    })
    .await?
    .unwrap();
    for _ in 0..2 {
        app.post(&format!("/cardapio/{public_id}/pedidos"))
            .json(&pedido(versao, produto, preco, &[ponto]))
            .await
            .assert_redirect();
    }
    let responsaveis = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "SELECT DISTINCT u.name, u.email FROM vendas v JOIN users u ON u.id = v.usuario_id
             WHERE v.canal = 'cardapio'"
        )
        .select_as::<(String, String)>()
        .await
    })
    .await?;
    assert_eq!(responsaveis.len(), 1, "{responsaveis:?}");
    assert_eq!(responsaveis[0].0, "Cardápio online");
    assert_ne!(responsaveis[0].1, isca);
    assert!(app::acesso::lojas_do_usuario(intruso as u64).await?.is_empty());
    let tecnico = na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM users WHERE name = 'Cardápio online' AND tecnico")
            .scalar::<i64>()
            .await
    })
    .await?
    .unwrap();
    // Conta técnica não tem loja para abrir nem perfil, mesmo com o vínculo de vendedor.
    assert!(app::acesso::lojas_do_usuario(tecnico as u64).await?.is_empty());
    assert!(app::acesso::perfil_na_loja(ze, tecnico).await?.is_none());

    app.post("/login")
        .form([("email", responsaveis[0].1.as_str()), ("password", "qualquer")])
        .await
        .assert_invalid(&["email"]);
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    let pessoas = app.get("/usuarios").with_cookies_from(&dono).await.assert_inertia();
    assert!(!pessoas.prop("pessoas").unwrap().to_string().contains("Cardápio online"));
    Ok(())
}

/// Pedido de retirada do X-Salada com a forma de pagamento e o troco dados.
fn pedido_pagando(versao: i64, produto: i64, preco: i64, ponto: i64, pagamento: Value) -> Value {
    let mut corpo = pedido(versao, produto, preco, &[ponto]);
    corpo
        .as_object_mut()
        .unwrap()
        .extend(pagamento.as_object().unwrap().clone());
    corpo
}

async fn pagamento_gravado(loja: i64) -> laravel::Result<Vec<(Option<String>, Option<i64>)>> {
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT pagamento_previsto, troco_para_centavos FROM vendas WHERE canal = 'cardapio' ORDER BY id"
        )
        .select_as::<(Option<String>, Option<i64>)>()
        .await
    })
    .await
}

// O cliente diz como vai pagar: cartão e dinheiro sempre; Pix só com a chave da loja cadastrada.
// Troco menor que o total é recusado.
#[laravel::test]
async fn cliente_escolhe_como_vai_pagar(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, public_id, versao) = ze_publicado(&app).await?;
    let (produto, preco, ponto) = x_salada(ze).await?;
    let rota = format!("/cardapio/{public_id}/pedidos");
    em_loja(ze, async |tx| db::query!(tx, "DELETE FROM chaves_pix").update().await).await?;
    app.get(&format!("/cardapio/{public_id}"))
        .await
        .assert_inertia()
        .equals("recebe_pix", false);

    let mut sem_forma = pedido(versao, produto, preco, &[ponto]);
    sem_forma.as_object_mut().unwrap().remove("pagamento");
    app.post(&rota).json(&sem_forma).await.assert_invalid(&["pagamento"]);
    app.post(&rota)
        .json(&pedido_pagando(
            versao,
            produto,
            preco,
            ponto,
            json!({ "pagamento": "pix_chave" }),
        ))
        .await
        .assert_invalid(&["itens"])
        .assert_json_path_where("errors.itens.0", |erro: String| erro.contains("não recebe Pix"));
    app.post(&rota)
        .json(&pedido_pagando(
            versao,
            produto,
            preco,
            ponto,
            json!({ "pagamento": "dinheiro", "troco_para_centavos": preco - 1 }),
        ))
        .await
        .assert_invalid(&["itens"])
        .assert_json_path_where("errors.itens.0", |erro: String| erro.contains("troco"));
    assert!(pagamento_gravado(ze).await?.is_empty());

    app.post(&rota)
        .json(&pedido_pagando(
            versao,
            produto,
            preco,
            ponto,
            json!({ "pagamento": "dinheiro", "troco_para_centavos": 10_000 }),
        ))
        .await
        .assert_redirect_contains(&format!("{rota}/"));
    app.post(&rota)
        .json(&pedido_pagando(
            versao,
            produto,
            preco,
            ponto,
            json!({ "pagamento": "cartao" }),
        ))
        .await
        .assert_redirect_contains(&format!("{rota}/"));
    assert_eq!(
        pagamento_gravado(ze).await?,
        vec![
            (Some("dinheiro".to_string()), Some(10_000)),
            (Some("cartao".to_string()), None)
        ]
    );
    Ok(())
}

// Com a chave da loja, quem escolheu Pix vê o copia e cola com o valor do pedido no acompanhamento.
#[laravel::test]
async fn pix_do_pedido_aparece_no_acompanhamento(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, public_id, versao) = ze_publicado(&app).await?;
    let (produto, preco, ponto) = x_salada(ze).await?;
    em_loja(ze, async |tx| {
        db::query!(tx, "DELETE FROM chaves_pix").update().await?;
        db::query!(
            tx,
            "INSERT INTO chaves_pix (tenant_id, modo, tipo, chave, recebedor, cidade, created_at, updated_at)
             VALUES ({ze}, 'chave', 'email', 'pix@lancheriadoze.test', 'Lancheria do Ze', 'Porto Alegre', now(), now())"
        )
        .update()
        .await
    })
    .await?;
    app.get(&format!("/cardapio/{public_id}"))
        .await
        .assert_inertia()
        .equals("recebe_pix", true);

    let resposta = app
        .post(&format!("/cardapio/{public_id}/pedidos"))
        .json(&pedido_pagando(
            versao,
            produto,
            preco,
            ponto,
            json!({ "pagamento": "pix_chave" }),
        ))
        .await;
    let destino = resposta.header("location").expect("redireciona").to_string();
    let pagina = app.get(&destino).await.assert_inertia();
    let pagina = pagina.equals("pagamento", "pix_chave").equals("pago", false);
    let codigo = pagina
        .prop("pix")
        .and_then(Value::as_str)
        .expect("copia e cola")
        .to_string();
    let campos = app::pix::decodificar(&codigo).expect("BR Code válido");
    assert_eq!(campos["26.01"], "pix@lancheriadoze.test");
    assert_eq!(campos["54"], format!("{}.{:02}", preco / 100, preco % 100));
    Ok(())
}

/// Liga ou desliga o módulo mesa da loja e devolve (id, código do QR) da mesa criada.
async fn mesa_com_qr(loja: i64, modulo: bool) -> laravel::Result<(i64, String)> {
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE configuracoes_loja SET modulos = modulos || jsonb_build_object('mesa', {modulo})"
        )
        .update()
        .await?;
        Ok(db::query!(
            tx,
            "INSERT INTO mesas (tenant_id, nome, created_at, updated_at) VALUES ({loja}, '7', now(), now())
             RETURNING id, codigo::text"
        )
        .select_as::<(i64, String)>()
        .await?
        .remove(0))
    })
    .await
}

fn pedido_na_mesa(versao: i64, produto: i64, preco: i64, ponto: i64, codigo: &str) -> Value {
    let mut corpo = pedido(versao, produto, preco, &[ponto]);
    let corpo_mut = corpo.as_object_mut().unwrap();
    corpo_mut.remove("pagamento");
    corpo_mut.insert("tipo_de_entrega".into(), json!("mesa"));
    corpo_mut.insert("mesa".into(), json!(codigo));
    corpo
}

// Pelo QR Code da mesa o cliente pede sentado: o pedido abre a comanda da mesa (ou entra na aberta)
// como lançamento do garçom, sem pedir pagamento. Código errado ou módulo desligado recusam.
#[laravel::test]
async fn pedido_pelo_qr_da_mesa_entra_na_comanda(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, public_id, versao) = ze_publicado(&app).await?;
    let (produto, preco, ponto) = x_salada(ze).await?;
    let (mesa, codigo) = mesa_com_qr(ze, true).await?;
    let rota = format!("/cardapio/{public_id}/pedidos");

    app.get(&format!("/cardapio/{public_id}?mesa={codigo}"))
        .await
        .assert_inertia()
        .equals("mesa.nome", "7")
        .equals("mesa.codigo", codigo.as_str());
    app.get(&format!(
        "/cardapio/{public_id}?mesa=00000000-0000-0000-0000-000000000000"
    ))
    .await
    .assert_inertia()
    .equals("mesa", Value::Null);

    app.post(&rota)
        .json(&pedido_na_mesa(
            versao,
            produto,
            preco,
            ponto,
            "00000000-0000-0000-0000-000000000000",
        ))
        .await
        .assert_invalid(&["itens"]);
    // Mesa livre: o QR não abre a mesa sozinho.
    app.post(&rota)
        .json(&pedido_na_mesa(versao, produto, preco, ponto, &codigo))
        .await
        .assert_invalid(&["itens"]);
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    app.post(&format!("/mesas/{mesa}/abertura"))
        .with_cookies_from(&vendedor)
        .header("referer", "/mesas")
        .await
        .assert_redirect();
    for _ in 0..2 {
        let resposta = app
            .post(&rota)
            .json(&pedido_na_mesa(versao, produto, preco, ponto, &codigo))
            .await;
        let destino = resposta.header("location").expect("redireciona").to_string();
        app.get(&destino).await.assert_inertia().equals("mesa", "7");
    }
    let (comandas, vendas) = em_loja(ze, async |tx| {
        let comandas = db::query!(
            tx,
            "SELECT count(*) FROM comandas WHERE mesa_id = {mesa} AND fechada_em IS NULL"
        )
        .scalar::<i64>()
        .await?
        .unwrap_or_default();
        let vendas = db::query!(
            tx,
            "SELECT count(*) FROM vendas v JOIN comandas c ON c.id = v.comanda_id
             WHERE c.mesa_id = {mesa} AND v.canal = 'mesa' AND v.pagamento_previsto IS NULL"
        )
        .scalar::<i64>()
        .await?
        .unwrap_or_default();
        Ok((comandas, vendas))
    })
    .await?;
    assert_eq!((comandas, vendas), (1, 2));

    // Conta fechada: o mesmo QR não pede mais.
    em_loja(ze, async |tx| {
        db::query!(tx, "UPDATE comandas SET fechada_em = now() WHERE mesa_id = {mesa}")
            .update()
            .await
    })
    .await?;
    app.post(&rota)
        .json(&pedido_na_mesa(versao, produto, preco, ponto, &codigo))
        .await
        .assert_invalid(&["itens"]);

    em_loja(ze, async |tx| {
        db::query!(
            tx,
            "UPDATE configuracoes_loja SET modulos = modulos || jsonb_build_object('mesa', false)"
        )
        .update()
        .await
    })
    .await?;
    app.post(&rota)
        .json(&pedido_na_mesa(versao, produto, preco, ponto, &codigo))
        .await
        .assert_invalid(&["itens"]);
    app.get(&format!("/cardapio/{public_id}?mesa={codigo}"))
        .await
        .assert_inertia()
        .equals("mesa", Value::Null);
    Ok(())
}

// H120: fora do horário ou em pausa, o cardápio diz por quê e o servidor recusa o pedido; a mesa,
// aberta pelo garçom, continua pedindo.
#[laravel::test]
async fn horario_e_pausa_fecham_o_cardapio_menos_a_mesa(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, public_id, versao) = ze_publicado(&app).await?;
    let (produto, preco, ponto) = x_salada(ze).await?;
    let rota = format!("/cardapio/{public_id}/pedidos");
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    let horarios = async |corpo: Value| {
        app.put("/cardapio-digital/horarios")
            .with_cookies_from(&gerente)
            .header("referer", "/cardapio-digital")
            .json(&corpo)
            .await
    };
    let funcionamento = async || {
        app.get(&format!("/cardapio/{public_id}"))
            .await
            .assert_inertia()
            .prop("funcionamento")
            .cloned()
            .unwrap()
    };
    let pedir = async || {
        app.post(&rota)
            .header("referer", &format!("/cardapio/{public_id}"))
            .json(&pedido(versao, produto, preco, &[ponto]))
            .await
    };

    horarios(json!({ "horarios": [{ "dia": 1, "abre": "25:00", "fecha": "23:00" }] }))
        .await
        .assert_invalid(&["horarios.0.abre"]);
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    app.put("/cardapio-digital/horarios")
        .with_cookies_from(&vendedor)
        .json(&json!({ "horarios": [] }))
        .await
        .assert_forbidden();

    // Mesa aberta com a loja aberta, antes do horário fechar o dia.
    let (mesa, codigo) = mesa_com_qr(ze, true).await?;
    app.post(&format!("/mesas/{mesa}/abertura"))
        .with_cookies_from(&vendedor)
        .header("referer", "/mesas")
        .await
        .assert_redirect();
    let nova = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "INSERT INTO mesas (tenant_id, nome, created_at, updated_at) VALUES ({ze}, '8', now(), now()) RETURNING id"
        )
        .scalar::<i64>()
        .await
    })
    .await?
    .unwrap();

    // Só abre daqui a três dias: hoje está fechado.
    let hoje = db::query!("SELECT extract(dow FROM now() AT TIME ZONE 'America/Sao_Paulo')::int4")
        .scalar::<i32>()
        .await?
        .unwrap();
    let dia = (hoje + 3) % 7;
    horarios(json!({ "horarios": [{ "dia": dia, "abre": "10:00", "fecha": "11:00" }] }))
        .await
        .assert_redirect_to("/cardapio-digital");
    let fechado = funcionamento().await;
    assert_eq!(fechado["aberto"], false);
    assert!(fechado["texto"].as_str().unwrap().ends_with("às 10:00"), "{fechado}");
    pedir().await.assert_invalid(&["itens"]);
    assert_eq!(vendas_do_cardapio(ze).await?, 0);

    // A mesa aberta antes de fechar não segue o horário (H180 CA5); mesa nova, sim.
    app.post(&format!("/mesas/{nova}/abertura"))
        .with_cookies_from(&vendedor)
        .header("referer", "/mesas")
        .await
        .assert_invalid(&["mesa"]);
    app.post(&rota)
        .json(&pedido_na_mesa(versao, produto, preco, ponto, &codigo))
        .await
        .assert_redirect_contains(&format!("/cardapio/{public_id}/pedidos/"));

    // Sem horário: aberto. A pausa fecha de novo, com a hora da volta ou até retomar.
    horarios(json!({ "horarios": [] })).await.assert_redirect();
    assert_eq!(funcionamento().await["aberto"], true);
    let pausar = async |corpo: Value| {
        app.post("/cardapio-digital/pausa")
            .with_cookies_from(&gerente)
            .header("referer", "/cardapio-digital")
            .json(&corpo)
            .await
            .assert_redirect_to("/cardapio-digital");
    };
    pausar(json!({ "minutos": 30 })).await;
    let pausado = funcionamento().await;
    assert_eq!(pausado["aberto"], false);
    assert!(
        pausado["texto"]
            .as_str()
            .unwrap()
            .starts_with("Pedidos pausados. Voltam às ")
    );
    pedir().await.assert_invalid(&["itens"]);
    pausar(json!({})).await;
    assert_eq!(funcionamento().await["texto"], "Pedidos pausados");
    app.delete("/cardapio-digital/pausa")
        .with_cookies_from(&gerente)
        .header("referer", "/cardapio-digital")
        .await
        .assert_redirect_to("/cardapio-digital");
    pedir()
        .await
        .assert_redirect_contains(&format!("/cardapio/{public_id}/pedidos/"));
    assert_eq!(vendas_do_cardapio(ze).await?, 1);
    Ok(())
}

// H122: pelo QR da mesa o cliente chama o garçom ou pede a conta; um chamado aberto por mesa; a tela
// Mesas recebe na hora e "Atendido" libera para chamar de novo.
#[laravel::test]
async fn mesa_chama_o_garcom_pelo_qr(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let transmissoes = laravel::broadcast::fake();
    let (ze, public_id, _) = ze_publicado(&app).await?;
    let (mesa, codigo) = mesa_com_qr(ze, true).await?;
    let rota = format!("/cardapio/{public_id}/chamados");
    let volta = format!("/cardapio/{public_id}?mesa={codigo}");
    let chamar = async |tipo: &str, codigo: &str| app.post(&rota).json(&json!({ "mesa": codigo, "tipo": tipo })).await;

    chamar("garcom", "00000000-0000-0000-0000-000000000000")
        .await
        .assert_invalid(&["mesa"]);
    chamar("pizza", &codigo).await.assert_invalid(&["tipo"]);
    // Mesa livre: quem tem a foto do QR não chama de fora.
    chamar("garcom", &codigo)
        .await
        .assert_invalid_messages(&[("mesa", "Mesa fechada. Peça ao garçom para abrir a mesa.")]);
    transmissoes.assert_broadcasted_times::<app::events::ChamadoDaMesa>(0);
    em_loja(ze, async |tx| {
        db::query!(
            tx,
            "INSERT INTO comandas (tenant_id, mesa_id, aberta_por, created_at, updated_at)
             SELECT {ze}, {mesa}, usuario_id, now(), now() FROM vinculos_loja_usuario LIMIT 1"
        )
        .insert()
        .await
    })
    .await?;
    chamar("garcom", &codigo).await.assert_redirect_to(&volta);
    // Chamar de novo, até pedindo a conta, não abre outro chamado nem avisa de novo.
    chamar("conta", &codigo).await.assert_redirect_to(&volta);
    transmissoes.assert_broadcasted_times::<app::events::ChamadoDaMesa>(1);
    transmissoes.assert_broadcasted_where::<app::events::ChamadoDaMesa>(|evento| {
        evento.channels == [format!("private-loja.{ze}.mesas")]
            && evento.payload["mesa"] == "7"
            && evento.payload["tipo"] == "garcom"
    });
    app.get(&volta).await.assert_inertia().equals("mesa.chamado", "garcom");

    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    app.get("/mesas")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .equals("mesas.0.chamado", "garcom");
    app.delete(&format!("/mesas/{mesa}/chamado"))
        .with_cookies_from(&vendedor)
        .header("referer", "/mesas")
        .await
        .assert_redirect_to("/mesas");
    app.get("/mesas")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .equals("mesas.0.chamado", Value::Null);
    chamar("conta", &codigo).await.assert_redirect_to(&volta);
    app.get(&volta).await.assert_inertia().equals("mesa.chamado", "conta");

    // Outra loja não atende o chamado desta.
    let gerente_centro = entrar(&app, "gerente@hamburgueriacentro.test").await;
    app.delete(&format!("/mesas/{mesa}/chamado"))
        .with_cookies_from(&gerente_centro)
        .header("referer", "/mesas")
        .await;
    app.get(&volta).await.assert_inertia().equals("mesa.chamado", "conta");

    // Sem o módulo de mesa, não há chamado.
    em_loja(ze, async |tx| {
        db::query!(
            tx,
            "UPDATE configuracoes_loja SET modulos = modulos || jsonb_build_object('mesa', false)"
        )
        .update()
        .await
    })
    .await?;
    chamar("garcom", &codigo).await.assert_not_found();
    Ok(())
}

// H123: o link do cardápio mostra nome, situação e imagem da loja na prévia do WhatsApp.
#[laravel::test]
async fn link_do_cardapio_tem_previa_com_nome_e_imagem(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, public_id, _) = ze_publicado(&app).await?;
    app.get(&format!("/cardapio/{public_id}"))
        .await
        .assert_ok()
        .assert_see(r#"property="og:title" content="Lancheria do Zé">"#)
        .assert_see("Cardápio digital de Lancheria do Zé: peça pelo link.");

    em_loja(ze, async |tx| {
        db::query!(tx, "UPDATE configuracoes_loja SET banner = 'lojas/ze/banner.jpg'")
            .update()
            .await
    })
    .await?;
    app.get(&format!("/cardapio/{public_id}"))
        .await
        .assert_see("/storage/lojas/ze/banner.jpg")
        .assert_see(r#"property="og:image" content="http://localhost:8000/storage/lojas/ze/banner.jpg""#);
    Ok(())
}

// Retirada levada na mesa (pedido do usuário, 2026-12-10): só pelo QR do balcão (`?no_local=1`),
// com a mesa escolhida numa lista. O link do delivery não mostra a opção e o servidor recusa sem ela.
#[laravel::test]
async fn levar_na_mesa_so_pelo_qr_do_balcao(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, public_id, versao) = ze_publicado(&app).await?;
    let (produto, preco, ponto) = x_salada(ze).await?;
    mesa_com_qr(ze, true).await?;
    let rota = format!("/cardapio/{public_id}/pedidos");

    app.get(&format!("/cardapio/{public_id}"))
        .await
        .assert_inertia()
        .equals("mesas_para_levar", json!([]));
    app.get(&format!("/cardapio/{public_id}?origem=whatsapp"))
        .await
        .assert_inertia()
        .equals("mesas_para_levar", json!([]));
    app.get(&format!("/cardapio/{public_id}?no_local=1"))
        .await
        .assert_inertia()
        .equals("mesas_para_levar", json!(["7"]));

    let mut corpo = pedido(versao, produto, preco, &[ponto]);
    corpo["levar_na_mesa"] = json!("7");
    app.post(&rota).json(&corpo).await.assert_invalid(&["itens"]);
    corpo["no_local"] = json!(true);
    corpo["levar_na_mesa"] = json!("99");
    app.post(&rota).json(&corpo).await.assert_invalid(&["itens"]);
    assert_eq!(vendas_do_cardapio(ze).await?, 0);

    corpo["levar_na_mesa"] = json!("7");
    let resposta = app.post(&rota).json(&corpo).await;
    let destino = resposta.header("location").expect("redireciona").to_string();
    app.get(&destino)
        .await
        .assert_inertia()
        .equals("levar_na_mesa", "7")
        .equals("mesa", Value::Null);
    let guardada = em_loja(ze, async |tx| {
        db::query!(tx, "SELECT levar_na_mesa FROM vendas WHERE canal = 'cardapio'")
            .scalar::<String>()
            .await
    })
    .await?;
    assert_eq!(guardada.as_deref(), Some("7"));

    // D-128: o pedido aparece na mesa 7, em Mesas; o Caixa recebe e o garçom marca a entrega.
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let mesas = app.get("/mesas").with_cookies_from(&vendedor).await.assert_inertia();
    mesas.has_count("mesas.0.para_levar", 1);
    let venda = mesas.prop("mesas.0.para_levar.0.id").and_then(Value::as_i64).unwrap();
    app.get("/caixa")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .equals("retiradas.0.levar_na_mesa", "7");
    app.post(&format!("/entregas-na-mesa/{venda}"))
        .with_cookies_from(&vendedor)
        .header("referer", "/mesas")
        .await
        .assert_redirect();
    app.get("/mesas")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .has_count("mesas.0.para_levar", 0);
    Ok(())
}

// Sem o módulo mesa, nem o QR do balcão mostra a opção.
#[laravel::test]
async fn sem_modulo_mesa_o_qr_do_balcao_nao_leva_na_mesa(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, public_id, _) = ze_publicado(&app).await?;
    mesa_com_qr(ze, false).await?;
    app.get(&format!("/cardapio/{public_id}?no_local=1"))
        .await
        .assert_inertia()
        .equals("mesas_para_levar", json!([]));
    Ok(())
}

// Fluxos separados (pedido do usuário, 2026-12-10): a retirada do cardápio vai para o painel de
// senhas com o nome do cliente (o do cadastro, achado pelo telefone, ou o que ele disse), e não para
// Entregas. Pelo QR do balcão não sai entrega.
#[laravel::test]
async fn retirada_vai_para_o_painel_de_senhas_com_o_nome(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, public_id, versao) = ze_publicado(&app).await?;
    let (produto, preco, ponto) = x_salada(ze).await?;
    em_loja(ze, async |tx| {
        db::query!(
            tx,
            "INSERT INTO clientes (tenant_id, nome, telefone, created_at, updated_at)
             VALUES ({ze}, 'Bruno Teixeira', '51988887777', now(), now())"
        )
        .insert()
        .await
    })
    .await?;
    let rota = format!("/cardapio/{public_id}/pedidos");

    let mut sem_cadastro = pedido(versao, produto, preco, &[ponto]);
    sem_cadastro["nome"] = json!("Marina Souza");
    app.post(&rota).json(&sem_cadastro).await.assert_redirect();
    let mut com_cadastro = pedido(versao, produto, preco, &[ponto]);
    com_cadastro["nome"] = json!("Bruninho");
    com_cadastro["celular"] = json!("(51) 98888-7777");
    app.post(&rota).json(&com_cadastro).await.assert_redirect();

    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let senhas = app.get("/senhas").with_cookies_from(&vendedor).await.assert_inertia();
    let nomes: Vec<String> = senhas
        .prop("preparando")
        .and_then(Value::as_array)
        .unwrap()
        .iter()
        .filter_map(|senha| senha["nome"].as_str().map(str::to_string))
        .collect();
    assert!(nomes.contains(&"Marina".to_string()), "{nomes:?}");
    assert!(nomes.contains(&"Bruno".to_string()), "{nomes:?}");
    app.get("/entregas")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .equals("entregas", json!([]));

    // A lista de vendas acha o pedido pelo nome e pelo celular que vieram nele, sem cadastro.
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    app.get("/vendas?busca=Marina")
        .with_cookies_from(&gerente)
        .await
        .assert_inertia()
        .has_count("vendas", 1)
        .equals("vendas.0.cliente", "Marina Souza");
    app.get("/vendas?busca=98888-7777")
        .with_cookies_from(&gerente)
        .await
        .assert_inertia()
        .has_count("vendas", 1)
        .equals("vendas.0.cliente", "Bruno Teixeira");

    let mut entrega_no_balcao = pedido(versao, produto, preco, &[ponto]);
    entrega_no_balcao["tipo_de_entrega"] = json!("entrega");
    entrega_no_balcao["no_local"] = json!(true);
    app.post(&rota)
        .json(&entrega_no_balcao)
        .await
        .assert_invalid(&["itens"]);
    Ok(())
}

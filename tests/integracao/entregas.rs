// H67 e H68: taxa de entrega pela regra da loja (RF-05 CA2, RN-06) e delivery próprio com endereço,
// estimativa, entregador e status (RF-05 CA1, CA3 a CA6).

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

/// Lancheria do Zé com o cardápio publicado: (loja, identificador público).
async fn ze() -> laravel::Result<(i64, String)> {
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
    em_loja(ze, async |tx| {
        db::query!(tx, "UPDATE configuracoes_loja SET cardapio_publicado = true")
            .update()
            .await
    })
    .await?;
    Ok((ze, public_id))
}

/// Pino da loja na Praça da Sé, pelo endereço em Configurações: a entrega por distância conta daqui.
async fn marcar_no_mapa(app: &Application, sessao: &TestResponse) {
    app.put("/configuracoes/endereco")
        .with_cookies_from(sessao)
        .header("referer", "/configuracoes")
        .json(
            &json!({ "endereco": { "cep": "01001-000", "logradouro": "Praça da Sé", "numero": "1",
                                     "bairro": "Sé", "cidade": "São Paulo", "uf": "SP",
                                     "latitude": -23.550520, "longitude": -46.633309 } }),
        )
        .await
        .assert_redirect();
}

async fn regra(app: &Application, sessao: &TestResponse, dados: Value) -> TestResponse {
    app.put("/entrega")
        .with_cookies_from(sessao)
        .header("referer", "/entrega")
        .json(&dados)
        .await
}

fn regra_fixa(centavos: i64) -> Value {
    json!({ "regra_de_entrega": "fixa", "taxa_fixa_centavos": centavos, "tempo_estimado_minutos": 35 })
}

/// Taxa cotada para o cliente: Ok(centavos) ou Err(motivo).
async fn cotar(app: &Application, public_id: &str, consulta: &str) -> Result<i64, String> {
    let resposta = app.get(&format!("/cardapio/{public_id}/taxa?{consulta}")).await;
    let corpo = resposta.json();
    match corpo["taxa_centavos"].as_i64() {
        Some(taxa) => Ok(taxa),
        None => Err(corpo["motivo"].as_str().unwrap_or_default().to_string()),
    }
}

/// Pedido de um Refrigerante lata (sem opções) com a versão atual do catálogo.
async fn pedido(app: &Application, ze: i64, public_id: &str, entrega: Value) -> laravel::Result<Value> {
    let pagina = app.get(&format!("/cardapio/{public_id}")).await.assert_inertia();
    let versao = pagina.prop("catalogo.versao").and_then(Value::as_i64).unwrap();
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
    let mut corpo = json!({
        "catalogo_versao": versao,
        "total_centavos": preco,
        "itens": [{ "produto_id": produto, "quantidade": 1, "preco_centavos": preco, "opcoes": [] }],
        "pagamento": "cartao",
    });
    corpo
        .as_object_mut()
        .unwrap()
        .extend(entrega.as_object().unwrap().clone());
    Ok(corpo)
}

fn endereco(bairro: &str) -> Value {
    json!({ "nome": "Ana", "telefone": "11999990000", "logradouro": "Rua das Flores", "numero": "10",
            "bairro": bairro, "cidade": "São Paulo" })
}

async fn enviar(app: &Application, public_id: &str, corpo: &Value) -> TestResponse {
    app.post(&format!("/cardapio/{public_id}/pedidos"))
        .header("referer", &format!("/cardapio/{public_id}"))
        .json(corpo)
        .await
}

async fn vendas_com_entrega(ze: i64) -> laravel::Result<i64> {
    Ok(em_loja(ze, async |tx| {
        db::query!(tx, "SELECT count(*) FROM vendas WHERE tipo_de_entrega IS NOT NULL")
            .scalar::<i64>()
            .await
    })
    .await?
    .unwrap_or_default())
}

// H67 CA1 e CA2: o Proprietário escolhe a regra; a taxa calculada aparece ao cliente.
#[laravel::test]
async fn loja_escolhe_a_regra_e_o_cliente_ve_a_taxa(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (_, public_id) = ze().await?;
    assert_eq!(
        cotar(&app, &public_id, "").await,
        Err("Esta loja não faz entrega.".into())
    );

    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    regra(&app, &gerente, regra_fixa(500)).await.assert_forbidden();

    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    regra(&app, &dono, regra_fixa(500)).await.assert_redirect();
    assert_eq!(cotar(&app, &public_id, "").await, Ok(500));
    app.get(&format!("/cardapio/{public_id}"))
        .await
        .assert_inertia()
        .equals("entrega.regra", "fixa")
        .equals("entrega.minutos.retirada", 35)
        .equals("entrega.minutos.entrega", json!([50, 55]));

    regra(
        &app,
        &dono,
        json!({ "regra_de_entrega": "bairro", "taxa_fixa_centavos": 0, "tempo_estimado_minutos": 35 }),
    )
    .await
    .assert_redirect();
    app.post("/taxas-por-bairro")
        .with_cookies_from(&dono)
        .header("referer", "/entrega")
        .json(&json!({ "bairro": "Centro", "valor_centavos": 700 }))
        .await
        .assert_redirect();
    assert_eq!(cotar(&app, &public_id, "bairro=centro").await, Ok(700));

    // Sem o pino da loja no mapa, não há de onde contar a distância.
    regra(
        &app,
        &dono,
        json!({ "regra_de_entrega": "distancia", "taxa_fixa_centavos": 0, "tempo_estimado_minutos": 35 }),
    )
    .await
    .assert_invalid(&["regra_de_entrega"]);
    marcar_no_mapa(&app, &dono).await;
    regra(
        &app,
        &dono,
        json!({ "regra_de_entrega": "distancia", "taxa_fixa_centavos": 0, "tempo_estimado_minutos": 35 }),
    )
    .await
    .assert_redirect();
    for (ate, valor) in [(2_000, 400), (5_000, 900)] {
        app.post("/faixas-de-distancia")
            .with_cookies_from(&dono)
            .header("referer", "/entrega")
            .json(&json!({ "ate_metros": ate, "valor_centavos": valor }))
            .await
            .assert_redirect();
    }
    // Avenida Paulista: cerca de 2,6 km da Praça da Sé.
    assert_eq!(
        cotar(&app, &public_id, "latitude=-23.561414&longitude=-46.655881").await,
        Ok(900)
    );
    assert_eq!(
        cotar(&app, &public_id, "latitude=-23.5510&longitude=-46.6340").await,
        Ok(400)
    );
    Ok(())
}

// Tempo de entrega = preparo + deslocamento da faixa; a tabela fecha sem buraco e, além da última
// faixa, bloqueia ou soma minutos por km.
#[laravel::test]
async fn tempo_de_entrega_soma_preparo_e_faixa(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (_, public_id) = ze().await?;
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    marcar_no_mapa(&app, &dono).await;
    regra(
        &app,
        &dono,
        json!({ "regra_de_entrega": "distancia", "taxa_fixa_centavos": 0, "tempo_estimado_minutos": 35 }),
    )
    .await
    .assert_redirect();
    app.post("/faixas-de-distancia")
        .with_cookies_from(&dono)
        .header("referer", "/entrega")
        .json(&json!({ "ate_metros": 50_000, "valor_centavos": 900 }))
        .await
        .assert_redirect();
    let minutos = async |consulta: &str| app.get(&format!("/cardapio/{public_id}/taxa?{consulta}")).await.json();
    let paulista = "latitude=-23.561414&longitude=-46.655881";
    // Uns 11 km ao sul da Sé.
    let longe = "latitude=-23.650000&longitude=-46.633309";

    // Padrão "cidade média": 2,6 km cai em 2 a 4 km (10 a 15 min), mais 35 de preparo.
    assert_eq!(minutos(paulista).await["minutos"], json!([45, 50]));
    // 11,1 km: dois km além dos 10, a 3 min cada, sobre 25 a 35.
    assert_eq!(minutos(longe).await["minutos"], json!([66, 76]));

    let tempos = async |dados: Value| {
        app.put("/entrega/tempos")
            .with_cookies_from(&dono)
            .header("referer", "/entrega")
            .json(&dados)
            .await
    };
    tempos(
        json!({ "faixas": [{ "de_km": 0, "ate_km": 2, "minimo": 5, "maximo": 8 },
                               { "de_km": 3, "ate_km": 4, "minimo": 8, "maximo": 12 }],
                   "alem_do_raio": "bloquear", "minutos_por_km_extra": 3 }),
    )
    .await
    .assert_invalid(&["faixas"]);
    tempos(
        json!({ "faixas": [{ "de_km": 0, "ate_km": 2, "minimo": 5, "maximo": 8 },
                               { "de_km": 2, "ate_km": 4, "minimo": 8, "maximo": 12 },
                               { "de_km": 4, "ate_km": 6, "minimo": 12, "maximo": 16 },
                               { "de_km": 6, "ate_km": 8, "minimo": 16, "maximo": 20 },
                               { "de_km": 8, "ate_km": 10, "minimo": 20, "maximo": 26 }],
                   "alem_do_raio": "bloquear", "minutos_por_km_extra": 3 }),
    )
    .await
    .assert_redirect();
    app.get("/entrega")
        .with_cookies_from(&dono)
        .await
        .assert_inertia()
        .equals("tempos.perfil", "interior")
        .equals("tempos.alem_do_raio", "bloquear");
    assert_eq!(minutos(paulista).await["minutos"], json!([43, 47]));
    assert!(
        minutos(longe).await["motivo"]
            .as_str()
            .unwrap()
            .contains("fora da área de entrega")
    );

    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    app.put("/entrega/tempos")
        .with_cookies_from(&gerente)
        .header("referer", "/entrega")
        .json(
            &json!({ "faixas": [{ "de_km": 0, "ate_km": 2, "minimo": 5, "maximo": 8 }],
                       "alem_do_raio": "bloquear", "minutos_por_km_extra": 3 }),
        )
        .await
        .assert_forbidden();
    Ok(())
}

// H67 CA3: bairro não atendido e distância fora das faixas impedem confirmar o delivery.
#[laravel::test]
async fn fora_da_area_nao_confirma_a_entrega(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, public_id) = ze().await?;
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    regra(
        &app,
        &dono,
        json!({ "regra_de_entrega": "bairro", "taxa_fixa_centavos": 0, "tempo_estimado_minutos": 35 }),
    )
    .await
    .assert_redirect();
    em_loja(ze, async |tx| {
        db::query!(
            tx,
            "INSERT INTO taxas_por_bairro (tenant_id, bairro, valor_centavos, created_at, updated_at)
             VALUES ({ze}, 'Centro', 700, now(), now())"
        )
        .insert()
        .await?;
        db::query!(
            tx,
            "INSERT INTO faixas_de_distancia (tenant_id, ate_metros, valor_centavos, created_at, updated_at)
             VALUES ({ze}, 1000, 400, now(), now())"
        )
        .insert()
        .await
    })
    .await?;
    assert!(
        cotar(&app, &public_id, "bairro=Longe")
            .await
            .unwrap_err()
            .contains("não entrega no bairro Longe")
    );
    let corpo = pedido(
        &app,
        ze,
        &public_id,
        json!({ "tipo_de_entrega": "entrega", "endereco": endereco("Longe"), "taxa_centavos": 700 }),
    )
    .await?;
    enviar(&app, &public_id, &corpo)
        .await
        .assert_invalid(&["itens"])
        .assert_json_path_where("errors.itens.0", |erro: String| {
            erro.contains("não entrega no bairro Longe")
        });

    marcar_no_mapa(&app, &dono).await;
    regra(
        &app,
        &dono,
        json!({ "regra_de_entrega": "distancia", "taxa_fixa_centavos": 0, "tempo_estimado_minutos": 35 }),
    )
    .await
    .assert_redirect();
    assert!(
        cotar(&app, &public_id, "latitude=-23.561414&longitude=-46.655881")
            .await
            .unwrap_err()
            .contains("fora da área de entrega")
    );
    let corpo = pedido(
        &app,
        ze,
        &public_id,
        json!({ "tipo_de_entrega": "entrega", "endereco": endereco("Centro"), "taxa_centavos": 400,
                "latitude": -23.561414, "longitude": -46.655881 }),
    )
    .await?;
    enviar(&app, &public_id, &corpo)
        .await
        .assert_invalid(&["itens"])
        .assert_json_path_where("errors.itens.0", |erro: String| {
            erro.contains("fora da área de entrega")
        });
    assert_eq!(vendas_com_entrega(ze).await?, 0);
    Ok(())
}

// H68 CA1: entrega exige endereço completo; retirada não exige endereço nem entregador.
#[laravel::test]
async fn entrega_exige_endereco_completo_e_retirada_nao(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, public_id) = ze().await?;
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    regra(&app, &dono, regra_fixa(500)).await.assert_redirect();

    let mut incompleto = endereco("Centro");
    incompleto["numero"] = json!("");
    let corpo = pedido(
        &app,
        ze,
        &public_id,
        json!({ "tipo_de_entrega": "entrega", "endereco": incompleto, "taxa_centavos": 500 }),
    )
    .await?;
    let resposta = enviar(&app, &public_id, &corpo).await;
    resposta.assert_invalid(&["itens"]);
    resposta.assert_json_path("errors.itens.0", "Endereço incompleto: falta número.");

    let corpo = pedido(&app, ze, &public_id, json!({ "tipo_de_entrega": "retirada" })).await?;
    enviar(&app, &public_id, &corpo).await.assert_redirect();
    let (tipo, status, taxa) = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "SELECT tipo_de_entrega, status_entrega, taxa_entrega_centavos::int8 FROM vendas WHERE canal = 'cardapio'"
        )
        .select_as::<(String, String, i64)>()
        .await
    })
    .await?
    .remove(0);
    assert_eq!((tipo.as_str(), status.as_str(), taxa), ("retirada", "recebido", 0));
    Ok(())
}

// H68 CA2 a CA4: estimativa ao operador e ao cliente, entregador associado e status pelo link.
// H113: acerto do entregador no fim do dia.
#[laravel::test]
async fn entrega_anda_do_recebido_ao_entregue(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, public_id) = ze().await?;
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    regra(&app, &dono, regra_fixa(500)).await.assert_redirect();
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    app.post("/entregadores")
        .with_cookies_from(&gerente)
        .header("referer", "/entrega")
        .json(&json!({ "nome": "Carlos Moto", "telefone": "11988887777" }))
        .await
        .assert_redirect();
    let entregador = em_loja(ze, async |tx| {
        db::query!(tx, "SELECT id FROM entregadores WHERE nome = 'Carlos Moto'")
            .scalar::<i64>()
            .await
    })
    .await?
    .unwrap();

    let corpo = pedido(
        &app,
        ze,
        &public_id,
        json!({ "tipo_de_entrega": "entrega", "endereco": endereco("Centro"), "taxa_centavos": 500 }),
    )
    .await?;
    let resposta = enviar(&app, &public_id, &corpo).await;
    let link = resposta.header("location").unwrap().to_string();
    app.get(&link)
        .await
        .assert_inertia()
        .equals("status", "recebido")
        // Sem a localização do cliente: 35 de preparo mais o máximo da faixa do meio (15 a 20 min).
        .equals("estimativa_minutos", 55);

    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let painel = app.get("/entregas").with_cookies_from(&vendedor).await.assert_inertia();
    painel
        .component("Entregas/Index")
        .equals("entregas.0.estimativa_minutos", 55)
        .equals("entregas.0.taxa_entrega_centavos", 500)
        .equals("entregas.0.entrega.bairro", "Centro");
    let venda = painel.prop("entregas.0.id").and_then(Value::as_i64).unwrap();

    let mudar = async |dados: Value| {
        app.put(&format!("/entregas/{venda}"))
            .with_cookies_from(&vendedor)
            .header("referer", "/entregas")
            .json(&dados)
            .await
    };
    mudar(json!({ "entregador_id": entregador })).await.assert_redirect();
    for _ in 0..3 {
        mudar(json!({ "avancar": true })).await.assert_redirect();
    }
    mudar(json!({ "avancar": true }))
        .await
        .assert_invalid(&["entregador_id"]);

    let (status, associado) = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "SELECT status_entrega, entregador_id FROM vendas WHERE id = {venda}"
        )
        .select_as::<(String, Option<i64>)>()
        .await
    })
    .await?
    .remove(0);
    assert_eq!((status.as_str(), associado), ("entregue", Some(entregador)));
    app.get(&link).await.assert_inertia().equals("status", "entregue");

    // Retirada não sai para entrega: de "em preparo" vai para "retirado", sem entregador.
    let corpo = pedido(&app, ze, &public_id, json!({ "tipo_de_entrega": "retirada" })).await?;
    let link = enviar(&app, &public_id, &corpo)
        .await
        .header("location")
        .unwrap()
        .to_string();
    let retirada = em_loja(ze, async |tx| {
        db::query!(tx, "SELECT id FROM vendas WHERE tipo_de_entrega = 'retirada'")
            .scalar::<i64>()
            .await
    })
    .await?
    .unwrap();
    for _ in 0..2 {
        app.put(&format!("/entregas/{retirada}"))
            .with_cookies_from(&vendedor)
            .header("referer", "/entregas")
            .json(&json!({ "avancar": true }))
            .await
            .assert_redirect();
    }
    app.get(&link).await.assert_inertia().equals("status", "retirado");

    // H113: o acerto do dia soma as entregas feitas por entregador; retirada e cancelada ficam fora.
    app.get("/entregas")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .has_count("acerto", 1)
        .equals("acerto.0.entregador", "Carlos Moto")
        .equals("acerto.0.entregas", 1)
        .equals("acerto.0.taxas_centavos", 500);
    // Vale a hora da entrega, não a do pedido: pedido de ontem entregue agora entra no acerto.
    em_loja(ze, async |tx| {
        db::query!(
            tx,
            "UPDATE vendas SET criada_no_aparelho_em = criada_no_aparelho_em - interval '1 day' WHERE id = {venda}"
        )
        .statement()
        .await
    })
    .await?;
    app.get("/entregas")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .equals("acerto.0.entregas", 1);
    em_loja(ze, async |tx| {
        db::query!(tx, "UPDATE vendas SET situacao = 'cancelada' WHERE id = {venda}")
            .statement()
            .await
    })
    .await?;
    app.get("/entregas")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .has_count("acerto", 0);
    Ok(())
}

// H69: a entrega lançada no PDV só entra com cliente e endereço dele; vira canal delivery.
#[laravel::test]
async fn entrega_do_pdv_exige_cliente_e_endereco(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, _) = ze().await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let catalogo = app.get("/sync/catalogo").with_cookies_from(&vendedor).await.json();
    let refri = catalogo["produtos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|produto| produto["nome"] == "Refrigerante lata")
        .unwrap()
        .clone();
    let (cliente, endereco) = em_loja(ze, async |tx| {
        let cliente = db::query!(
            tx,
            "INSERT INTO clientes (tenant_id, nome, telefone, created_at, updated_at)
             VALUES ({ze}, 'Elisa Rocha', '51987654321', now(), now()) RETURNING id"
        )
        .scalar::<i64>()
        .await?
        .unwrap();
        let endereco = db::query!(
            tx,
            "INSERT INTO enderecos_de_cliente (tenant_id, cliente_id, logradouro, numero, bairro, cidade, created_at, updated_at)
             VALUES ({ze}, {cliente}, 'Rua das Flores', '120', 'Centro', 'Porto Alegre', now(), now()) RETURNING id"
        )
        .scalar::<i64>()
        .await?
        .unwrap();
        Ok((cliente, endereco))
    })
    .await?;
    let venda = |id: &str, sequencia: i64, entrega: Value| {
        let mut dados = json!({
            "numero": format!("A1B2-{sequencia:04}"), "catalogo_versao": catalogo["versao"], "total_centavos": refri["preco_centavos"],
            "itens": [{ "produto_id": refri["id"], "quantidade": 1, "preco_centavos": refri["preco_centavos"] }],
        });
        dados
            .as_object_mut()
            .unwrap()
            .extend(entrega.as_object().unwrap().clone());
        json!({ "id": id, "loja": ze, "tipo": "venda_criada", "aparelho": "A1B2", "sequencia": sequencia,
                "criado_em": "2026-12-09T12:00:00-03:00", "dados": dados })
    };
    let enviar = async |evento: Value| {
        let resposta = app
            .post("/sync/eventos")
            .with_cookies_from(&vendedor)
            .json(&json!({ "eventos": [evento] }))
            .await;
        resposta.assert_ok();
        resposta.json()[0]["estado"].as_str().unwrap().to_string()
    };

    let sem_endereco = venda(
        "0195f4a0-0000-7000-8000-000000690001",
        1,
        json!({ "tipo_de_entrega": "entrega", "cliente_id": cliente }),
    );
    assert_eq!(enviar(sem_endereco).await, "rejeitado");
    let completa = venda(
        "0195f4a0-0000-7000-8000-000000690002",
        2,
        json!({ "tipo_de_entrega": "entrega", "cliente_id": cliente, "endereco_id": endereco }),
    );
    assert_eq!(enviar(completa).await, "confirmado");
    let retirada = venda(
        "0195f4a0-0000-7000-8000-000000690003",
        3,
        json!({ "tipo_de_entrega": "retirada" }),
    );
    assert_eq!(enviar(retirada).await, "confirmado");

    let vendas = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "SELECT canal, tipo_de_entrega, entrega->>'nome' FROM vendas WHERE tipo_de_entrega IS NOT NULL ORDER BY numero"
        )
        .select_as::<(String, String, Option<String>)>()
        .await
    })
    .await?;
    assert_eq!(
        vendas,
        [
            ("delivery".into(), "entrega".into(), Some("Elisa Rocha".into())),
            ("balcao".into(), "retirada".into(), None),
        ]
    );
    Ok(())
}

// C-014: a entrega do PDV leva a taxa, e o pagamento só quita com itens mais taxa. O PDV recebe a regra
// da loja e o bairro dos endereços para calcular a taxa sem internet.
#[laravel::test]
async fn entrega_do_pdv_cobra_a_taxa(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, _) = ze().await?;
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    regra(&app, &dono, regra_fixa(600)).await.assert_redirect();
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let catalogo = app.get("/sync/catalogo").with_cookies_from(&vendedor).await.json();
    let refri = catalogo["produtos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|produto| produto["nome"] == "Refrigerante lata")
        .unwrap()
        .clone();
    let preco = refri["preco_centavos"].as_i64().unwrap();
    let (cliente, endereco) = em_loja(ze, async |tx| {
        let cliente = db::query!(
            tx,
            "INSERT INTO clientes (tenant_id, nome, telefone, created_at, updated_at)
             VALUES ({ze}, 'Elisa Rocha', '51987654321', now(), now()) RETURNING id"
        )
        .scalar::<i64>()
        .await?
        .unwrap();
        let endereco = db::query!(
            tx,
            "INSERT INTO enderecos_de_cliente (tenant_id, cliente_id, logradouro, numero, bairro, cidade, created_at, updated_at)
             VALUES ({ze}, {cliente}, 'Rua das Flores', '120', 'Centro', 'Porto Alegre', now(), now()) RETURNING id"
        )
        .scalar::<i64>()
        .await?
        .unwrap();
        Ok((cliente, endereco))
    })
    .await?;
    app.post("/caixas")
        .with_cookies_from(&vendedor)
        .json(&json!({ "aparelho": "A1B2", "valor_inicial_centavos": 10000 }))
        .await
        .assert_redirect();
    let pdv = app.get("/pdv").with_cookies_from(&vendedor).await.assert_inertia();
    pdv.equals("entrega.regra", "fixa")
        .equals("entrega.taxa_fixa_centavos", 600);

    let venda = "0195f4a0-0000-7000-8000-000000140001";
    let evento = |id: &str, sequencia: i64, tipo: &str, dados: Value| {
        json!({ "id": id, "loja": ze, "tipo": tipo, "aparelho": "A1B2", "sequencia": sequencia,
                "criado_em": "2026-12-09T12:00:00-03:00", "dados": dados })
    };
    let item = json!([{ "produto_id": refri["id"], "quantidade": 1, "preco_centavos": preco }]);
    let resposta = app
        .post("/sync/eventos")
        .with_cookies_from(&vendedor)
        .json(&json!({ "eventos": [
            evento("0195f4a0-0000-7000-8000-000000140009", 1, "venda_criada",
                   json!({ "numero": "A1B2-0001", "catalogo_versao": catalogo["versao"], "total_centavos": preco,
                           "itens": item, "tipo_de_entrega": "entrega", "cliente_id": cliente,
                           "endereco_id": endereco, "taxa_entrega_centavos": -1 })),
            evento(venda, 2, "venda_criada",
                   json!({ "numero": "A1B2-0002", "catalogo_versao": catalogo["versao"], "total_centavos": preco,
                           "itens": item, "tipo_de_entrega": "entrega", "cliente_id": cliente,
                           "endereco_id": endereco, "taxa_entrega_centavos": 600 })),
            evento("0195f4a0-0000-7000-8000-000000140002", 3, "pagamento_registrado",
                   json!({ "venda": venda, "partes": [{ "forma": "dinheiro", "valor_centavos": preco + 600,
                                                         "recebido_centavos": preco + 600 }] })),
        ] }))
        .await;
    resposta.assert_ok();
    let estados: Vec<String> = resposta
        .json()
        .as_array()
        .unwrap()
        .iter()
        .map(|resultado| resultado["estado"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(
        estados,
        ["rejeitado", "confirmado", "confirmado"],
        "{:?}",
        resposta.json()
    );
    let (taxa, situacao) = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "SELECT taxa_entrega_centavos::int8, situacao FROM vendas WHERE uuid = {venda}::uuid"
        )
        .select_as::<(i64, String)>()
        .await
    })
    .await?
    .remove(0);
    assert_eq!((taxa, situacao.as_str()), (600, "paga"));
    Ok(())
}

// H142: o entregador abre o link sem login e marca "Saí" e "Entreguei". Trocar de entregador troca
// o link; depois de entregue, o link não mostra mais o pedido.
#[laravel::test]
async fn entregador_avanca_a_entrega_pelo_link(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, public_id) = ze().await?;
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    regra(&app, &dono, regra_fixa(500)).await.assert_redirect();
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    for nome in ["Carlos Moto", "Bia Bike"] {
        app.post("/entregadores")
            .with_cookies_from(&gerente)
            .header("referer", "/entrega")
            .json(&json!({ "nome": nome, "telefone": "11988887777" }))
            .await
            .assert_redirect();
    }
    let entregador = async |nome: &str| {
        let nome = nome.to_string();
        em_loja(ze, async |tx| {
            db::query!(tx, "SELECT id FROM entregadores WHERE nome = {nome}")
                .scalar::<i64>()
                .await
        })
        .await
        .unwrap()
        .unwrap()
    };
    let corpo = pedido(
        &app,
        ze,
        &public_id,
        json!({ "tipo_de_entrega": "entrega", "endereco": endereco("Centro"), "taxa_centavos": 500 }),
    )
    .await?;
    enviar(&app, &public_id, &corpo).await.assert_redirect();

    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let venda = app
        .get("/entregas")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .equals("entregas.0.link_do_entregador", Value::Null)
        .prop("entregas.0.id")
        .and_then(Value::as_i64)
        .unwrap();
    let escolher = async |id: i64| {
        app.put(&format!("/entregas/{venda}"))
            .with_cookies_from(&vendedor)
            .header("referer", "/entregas")
            .json(&json!({ "entregador_id": id }))
            .await
            .assert_redirect();
        let link = app
            .get("/entregas")
            .with_cookies_from(&vendedor)
            .await
            .assert_inertia()
            .prop("entregas.0.link_do_entregador")
            .and_then(|link| link.as_str().map(str::to_string))
            .unwrap();
        let caminho = &link[link.find("/entregador/").unwrap()..];
        assert!(caminho.starts_with(&format!("/entregador/{public_id}/")));
        caminho.to_string()
    };
    let status = async || {
        em_loja(ze, async |tx| {
            db::query!(tx, "SELECT status_entrega FROM vendas WHERE id = {venda}")
                .scalar::<String>()
                .await
        })
        .await
        .unwrap()
        .unwrap()
    };
    let passo = async |link: &str, acao: &str| {
        app.put(link)
            .header("referer", link)
            .json(&json!({ "acao": acao }))
            .await
    };

    let do_carlos = escolher(entregador("Carlos Moto").await).await;
    // O mesmo entregador de novo não troca o link.
    assert_eq!(escolher(entregador("Carlos Moto").await).await, do_carlos);
    app.get(&do_carlos)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Entregador/Show")
        .equals("terminou", false)
        .equals("entrega.entrega.bairro", "Centro")
        .equals("entrega.entrega.telefone", "11999990000");

    // "Entreguei" antes de sair não pula etapa; "Saí" duas vezes não marca entregue.
    passo(&do_carlos, "entregue").await.assert_redirect_to(&do_carlos);
    assert_eq!(status().await, "recebido");
    passo(&do_carlos, "saiu").await.assert_redirect_to(&do_carlos);
    passo(&do_carlos, "saiu").await.assert_redirect_to(&do_carlos);
    assert_eq!(status().await, "saiu_para_entrega");
    passo(&do_carlos, "voltei").await.assert_invalid(&["acao"]);

    // Outro entregador: o link do Carlos para de valer.
    let da_bia = escolher(entregador("Bia Bike").await).await;
    assert_ne!(da_bia, do_carlos);
    app.get(&do_carlos).await.assert_not_found();
    passo(&do_carlos, "entregue").await.assert_not_found();

    passo(&da_bia, "entregue").await.assert_redirect_to(&da_bia);
    assert_eq!(status().await, "entregue");
    let terminada = app.get(&da_bia).await.assert_inertia();
    let terminada = terminada.equals("terminou", true);
    assert!(terminada.prop("entrega").is_none());

    // Link inventado ou de outra loja: nada.
    app.get(&format!("/entregador/{public_id}/00000000-0000-4000-8000-000000000000"))
        .await
        .assert_not_found();
    Ok(())
}

// H121: entrega abaixo do mínimo é recusada com o valor; retirada não tem mínimo; o cardápio recebe
// o mínimo para mostrar quanto falta.
#[laravel::test]
async fn entrega_abaixo_do_pedido_minimo_nao_confirma(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, public_id) = ze().await?;
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    let mut com_minimo = regra_fixa(500);
    com_minimo["pedido_minimo_centavos"] = json!(-1);
    regra(&app, &dono, com_minimo.clone())
        .await
        .assert_invalid(&["pedido_minimo_centavos"]);
    com_minimo["pedido_minimo_centavos"] = json!(5000);
    regra(&app, &dono, com_minimo).await.assert_redirect();
    app.get(&format!("/cardapio/{public_id}"))
        .await
        .assert_inertia()
        .equals("entrega.minimo_centavos", 5000);

    let entrega = pedido(
        &app,
        ze,
        &public_id,
        json!({ "tipo_de_entrega": "entrega", "endereco": endereco("Centro"), "taxa_centavos": 500 }),
    )
    .await?;
    enviar(&app, &public_id, &entrega)
        .await
        .assert_invalid(&["itens"])
        .assert_json_path_where("errors.itens.0", |erro: String| {
            erro == "Pedido mínimo para entrega: R$ 50,00."
        });
    assert_eq!(vendas_com_entrega(ze).await?, 0);

    let retirada = pedido(&app, ze, &public_id, json!({ "tipo_de_entrega": "retirada" })).await?;
    enviar(&app, &public_id, &retirada).await.assert_redirect();
    assert_eq!(vendas_com_entrega(ze).await?, 1);
    Ok(())
}

// D-125 e D-126: a retirada é recebida no Caixa e marcada "Retirado"; a entrega paga na porta é
// recebida no acerto do entregador. O relatório conta as entregas por entregador.
#[laravel::test]
async fn retirada_no_caixa_e_entrega_no_acerto(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (ze, public_id) = ze().await?;
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    regra(&app, &dono, regra_fixa(500)).await.assert_redirect();
    app.post("/entregadores")
        .with_cookies_from(&dono)
        .header("referer", "/entrega")
        .json(&json!({ "nome": "Carlos Moto", "telefone": "11988887777" }))
        .await
        .assert_redirect();
    let entregador = em_loja(ze, async |tx| {
        db::query!(tx, "SELECT id FROM entregadores WHERE nome = 'Carlos Moto'")
            .scalar::<i64>()
            .await
    })
    .await?
    .unwrap();
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    app.post("/caixas")
        .with_cookies_from(&vendedor)
        .json(&json!({ "aparelho": "A1B2", "valor_inicial_centavos": 10000 }))
        .await
        .assert_redirect();
    let situacao = async |venda: i64| -> laravel::Result<(String, String)> {
        Ok(em_loja(ze, async |tx| {
            db::query!(tx, "SELECT situacao, status_entrega FROM vendas WHERE id = {venda}")
                .select_as::<(String, String)>()
                .await
        })
        .await?
        .remove(0))
    };

    // Retirada: aparece no Caixa até alguém receber e marcar "Retirado".
    let corpo = pedido(
        &app,
        ze,
        &public_id,
        json!({ "tipo_de_entrega": "retirada", "pagamento": "dinheiro", "nome": "Ana Lima" }),
    )
    .await?;
    enviar(&app, &public_id, &corpo).await.assert_redirect();
    let caixa = app.get("/caixa").with_cookies_from(&vendedor).await.assert_inertia();
    caixa
        .has_count("retiradas", 1)
        .equals("retiradas.0.nome", "Ana Lima")
        .equals("retiradas.0.pagamento_previsto", "dinheiro");
    let retirada = caixa.prop("retiradas.0.id").and_then(Value::as_i64).unwrap();
    let receber = async |rota: String, dados: Value| {
        app.post(&rota)
            .with_cookies_from(&vendedor)
            .header("referer", "/caixa")
            .json(&dados)
            .await
    };
    receber(format!("/retiradas/{retirada}"), json!({ "aparelho": "A1B2" }))
        .await
        .assert_invalid(&["forma"]);
    receber(
        format!("/retiradas/{retirada}"),
        json!({ "aparelho": "A1B2", "forma": "dinheiro", "recebido_centavos": 10000 }),
    )
    .await
    .assert_redirect();
    assert_eq!(situacao(retirada).await?, ("paga".into(), "retirado".into()));
    app.get("/caixa")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .has_count("retiradas", 0);

    // Entrega paga na porta: depois de entregue, o caixa recebe no acerto.
    let corpo = pedido(
        &app,
        ze,
        &public_id,
        json!({ "tipo_de_entrega": "entrega", "endereco": endereco("Centro"), "taxa_centavos": 500 }),
    )
    .await?;
    enviar(&app, &public_id, &corpo).await.assert_redirect();
    let painel = app.get("/entregas").with_cookies_from(&vendedor).await.assert_inertia();
    let venda = painel.prop("entregas.0.id").and_then(Value::as_i64).unwrap();
    painel.has_count("a_receber", 0);
    let mudar = async |dados: Value| {
        app.put(&format!("/entregas/{venda}"))
            .with_cookies_from(&vendedor)
            .header("referer", "/entregas")
            .json(&dados)
            .await
            .assert_redirect();
    };
    mudar(json!({ "entregador_id": entregador })).await;
    for _ in 0..3 {
        mudar(json!({ "avancar": true })).await;
    }
    app.get("/entregas")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .has_count("a_receber", 1)
        .equals("a_receber.0.entregador", "Carlos Moto");
    let acerto = format!("/entregas/{venda}/acerto");
    receber(acerto.clone(), json!({ "aparelho": "A1B2", "forma": "cartao" }))
        .await
        .assert_invalid(&["forma"]);
    receber(
        acerto,
        json!({ "aparelho": "A1B2", "forma": "cartao", "cartao_tipo": "debito", "bandeira": "Visa" }),
    )
    .await
    .assert_redirect();
    assert_eq!(situacao(venda).await?, ("paga".into(), "entregue".into()));

    app.get("/relatorios/entregadores")
        .with_cookies_from(&dono)
        .await
        .assert_inertia()
        .component("Relatorios/Entregadores")
        .has_count("entregadores", 1)
        .equals("entregadores.0.entregador", "Carlos Moto")
        .equals("entregadores.0.entregas", 1)
        .equals("entregadores.0.a_receber_centavos", 0);
    Ok(())
}

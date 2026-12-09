// H62: venda sem rede de ponta a ponta (RF-23 CA2, CA3 e CA5, RNF-13). O lote do aparelho reenviado
// depois da queda aplica venda, pagamento e movimento uma vez só; a comanda impressa pelo agente local
// sem servidor volta com o mesmo UUID, para não sair de novo (D-56).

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

fn evento(id: &str, loja: i64, tipo: &str, sequencia: i64, dados: Value) -> Value {
    json!({
        "id": id, "loja": loja, "tipo": tipo, "aparelho": "A1B2", "sequencia": sequencia,
        "criado_em": "2026-12-08T20:00:00-03:00", "dados": dados,
    })
}

async fn contar(loja: i64, sql: &'static str) -> laravel::Result<i64> {
    Ok(em_loja(loja, async |tx| match sql {
        "vendas" => db::query!(tx, "SELECT count(*) FROM vendas").scalar::<i64>().await,
        "pagamentos" => db::query!(tx, "SELECT count(*) FROM pagamentos").scalar::<i64>().await,
        "movimentos" => {
            db::query!(tx, "SELECT count(*) FROM movimentos_do_caixa")
                .scalar::<i64>()
                .await
        }
        _ => {
            db::query!(
                tx,
                "SELECT count(*) FROM documentos_impressao WHERE tipo = 'comanda_cozinha'"
            )
            .scalar::<i64>()
            .await
        }
    })
    .await?
    .unwrap_or_default())
}

const VENDA: &str = "0195f4a0-0000-7000-8000-000000620001";
const PAGAMENTO: &str = "0195f4a0-0000-7000-8000-000000620002";
const SANGRIA: &str = "0195f4a0-0000-7000-8000-000000620003";
const COMANDA: &str = "0195f4a0-0000-7000-8000-0000006200c1";

// CA2: ao reconectar, venda, pagamento e movimento entram uma vez; reenviar o lote inteiro devolve os
// mesmos resultados sem novo efeito. A comanda local vira o documento da venda, com o mesmo UUID.
#[laravel::test]
async fn lote_da_queda_aplica_uma_vez_e_reenvio_nao_duplica(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    app.post("/caixas")
        .with_cookies_from(&vendedor)
        .json(&json!({ "aparelho": "A1B2", "valor_inicial_centavos": 10000 }))
        .await
        .assert_redirect_to("/caixa");
    let catalogo = app.get("/sync/catalogo").with_cookies_from(&vendedor).await.json();
    let refri = catalogo["produtos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|produto| produto["nome"] == "Refrigerante lata")
        .and_then(|produto| produto["id"].as_i64())
        .unwrap();
    let (vendas, pagamentos, movimentos, comandas) = (
        contar(ze, "vendas").await?,
        contar(ze, "pagamentos").await?,
        contar(ze, "movimentos").await?,
        contar(ze, "comandas").await?,
    );

    let lote = json!({ "eventos": [
        evento(VENDA, ze, "venda_criada", 1, json!({
            "numero": "A1B2-0621", "catalogo_versao": catalogo["versao"], "total_centavos": 1400,
            "comanda_local": COMANDA,
            "itens": [{ "produto_id": refri, "quantidade": 2, "preco_centavos": 700 }],
        })),
        evento(PAGAMENTO, ze, "pagamento_registrado", 2, json!({
            "venda": VENDA, "partes": [{ "forma": "dinheiro", "valor_centavos": 1400 }],
        })),
        evento(SANGRIA, ze, "movimento_caixa", 3, json!({
            "tipo": "sangria", "valor_centavos": 2000, "motivo": "Depósito",
        })),
    ] });
    let primeira = app.post("/sync/eventos").with_cookies_from(&vendedor).json(&lote).await;
    primeira.assert_ok();
    let primeira = primeira.json();
    assert_eq!(
        primeira
            .as_array()
            .unwrap()
            .iter()
            .map(|resultado| resultado["estado"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["confirmado", "confirmado", "confirmado"],
        "{primeira}"
    );

    // A conexão cai antes da resposta chegar: o aparelho manda o mesmo lote de novo.
    let segunda = app.post("/sync/eventos").with_cookies_from(&vendedor).json(&lote).await;
    segunda.assert_ok();
    assert_eq!(segunda.json(), primeira);

    assert_eq!(contar(ze, "vendas").await?, vendas + 1);
    assert_eq!(contar(ze, "pagamentos").await?, pagamentos + 1);
    assert_eq!(contar(ze, "movimentos").await?, movimentos + 1);
    // Uma comanda só, com o UUID da que o agente já imprimiu sem servidor.
    assert_eq!(contar(ze, "comandas").await?, comandas + 1);
    let comanda = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "SELECT conteudo FROM documentos_impressao WHERE id = '0195f4a0-0000-7000-8000-0000006200c1'"
        )
        .scalar::<String>()
        .await
    })
    .await?;
    assert_eq!(
        comanda.as_deref(),
        Some("COZINHA - Pedido A1B2-0621\n2x Refrigerante lata")
    );
    let situacao = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "SELECT situacao FROM vendas WHERE uuid = '0195f4a0-0000-7000-8000-000000620001'"
        )
        .scalar::<String>()
        .await
    })
    .await?;
    assert_eq!(situacao.as_deref(), Some("paga"));
    Ok(())
}

// O PDV só recebe o segredo do caminho local quando a loja tem agente pareado; a tela Impressoras
// mostra o segredo para configurar o agente. Cada loja tem o seu.
#[laravel::test]
async fn pdv_recebe_o_segredo_do_agente_so_com_agente_pareado(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let centro = loja("Hamburgueria Centro").await?;
    let segredo = |loja: i64| async move {
        em_loja(loja, async |tx| {
            db::query!(tx, "SELECT segredo_do_agente FROM configuracoes_loja")
                .scalar::<String>()
                .await
        })
        .await
        .map(|segredo| segredo.expect("segredo"))
    };
    let (do_ze, do_centro) = (segredo(ze).await?, segredo(centro).await?);
    assert_eq!(do_ze.len(), 32);
    assert_ne!(do_ze, do_centro);

    em_loja(ze, async |tx| {
        db::query!(tx, "UPDATE agentes_impressao SET revogado_em = now()")
            .update()
            .await
    })
    .await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    app.get("/pdv")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .equals("agente_local", Value::Null);

    em_loja(ze, async |tx| {
        db::query!(
            tx,
            "INSERT INTO agentes_impressao (tenant_id, nome, segredo_hash, created_at, updated_at)
             VALUES ({ze}, 'Caixa 1', repeat('a', 64), now(), now())"
        )
        .insert()
        .await
    })
    .await?;
    app.get("/pdv")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .equals("agente_local", do_ze.as_str());
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    app.get("/impressoras")
        .with_cookies_from(&dono)
        .await
        .assert_inertia()
        .equals("segredo_do_agente", do_ze.as_str());
    Ok(())
}

// D-56: com a separação por estação ligada, a comanda que o agente imprimiu sem servidor continua
// sendo uma só, com o UUID dela e sem estação; a venda com servidor segue separada (H43).
#[laravel::test]
async fn comanda_local_sai_inteira_mesmo_com_separacao_por_estacao(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    for (nome, padrao) in [("Chapa", true), ("Bar", false)] {
        app.post("/estacoes")
            .with_cookies_from(&dono)
            .json(&json!({ "nome": nome, "impressora_id": null, "padrao": padrao }))
            .await
            .assert_redirect_to("/impressoras");
    }
    let (bar, bebidas) = em_loja(ze, async |tx| {
        let bar = db::query!(tx, "SELECT id FROM estacoes WHERE nome = 'Bar'")
            .scalar::<i64>()
            .await?;
        let bebidas = db::query!(tx, "SELECT id FROM categorias WHERE nome = 'Bebidas'")
            .scalar::<i64>()
            .await?;
        Ok((bar.expect("bar"), bebidas.expect("bebidas")))
    })
    .await?;
    app.put(&format!("/categorias/{bebidas}/estacao"))
        .with_cookies_from(&dono)
        .json(&json!({ "estacao_id": bar }))
        .await
        .assert_redirect_to("/impressoras");
    app.put("/separacao-por-estacao")
        .with_cookies_from(&dono)
        .json(&json!({ "separar": true }))
        .await
        .assert_redirect_to("/impressoras");

    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let catalogo = app.get("/sync/catalogo").with_cookies_from(&vendedor).await.json();
    let produto = |nome: &str| -> Value {
        catalogo["produtos"]
            .as_array()
            .unwrap()
            .iter()
            .find(|produto| produto["nome"] == nome)
            .unwrap()
            .clone()
    };
    let (lanche, refri) = (produto("X-Burger"), produto("Refrigerante lata"));
    let preco = |produto: &Value| produto["preco_centavos"].as_i64().unwrap();
    let itens = json!([
        { "produto_id": lanche["id"], "quantidade": 1, "preco_centavos": preco(&lanche) },
        { "produto_id": refri["id"], "quantidade": 1, "preco_centavos": preco(&refri) },
    ]);
    let total = preco(&lanche) + preco(&refri);
    let venda = |id: &str, sequencia: i64, numero: &str, local: Option<&str>| {
        evento(
            id,
            ze,
            "venda_criada",
            sequencia,
            json!({
                "numero": numero, "catalogo_versao": catalogo["versao"], "total_centavos": total,
                "comanda_local": local, "itens": itens,
            }),
        )
    };
    let resposta = app
        .post("/sync/eventos")
        .with_cookies_from(&vendedor)
        .json(&json!({ "eventos": [
            venda("0195f4a0-0000-7000-8000-000000620011", 1, "A1B2-0631", Some(COMANDA)),
            venda("0195f4a0-0000-7000-8000-000000620012", 2, "A1B2-0632", None),
        ] }))
        .await;
    resposta.assert_ok();
    assert_eq!(resposta.json()[0]["estado"], "confirmado", "{}", resposta.json());
    assert_eq!(resposta.json()[1]["estado"], "confirmado", "{}", resposta.json());

    let comandas = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "SELECT id::text, estacao_id, conteudo FROM documentos_impressao
             WHERE tipo = 'comanda_cozinha' ORDER BY created_at, conteudo"
        )
        .select_as::<(String, Option<i64>, String)>()
        .await
    })
    .await?;
    let local: Vec<_> = comandas
        .iter()
        .filter(|(_, _, conteudo)| conteudo.contains("A1B2-0631"))
        .collect();
    assert_eq!(local.len(), 1, "{comandas:?}");
    assert_eq!(local[0].0, COMANDA);
    assert_eq!(local[0].1, None);
    assert!(
        local[0].2.contains("X-Burger") && local[0].2.contains("Refrigerante lata"),
        "{}",
        local[0].2
    );
    // A venda com servidor sai separada: uma comanda por estação.
    let separadas: Vec<_> = comandas
        .iter()
        .filter(|(_, _, conteudo)| conteudo.contains("A1B2-0632"))
        .collect();
    assert_eq!(separadas.len(), 2, "{comandas:?}");
    assert!(separadas.iter().all(|(_, estacao, _)| estacao.is_some()));
    Ok(())
}

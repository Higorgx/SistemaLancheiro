// H43: estações e comanda separada por categoria (RF-07 CA1 a CA5 e erro, RF-18 CA3, RN-07, RN-08).

use crate::comum;

use app::impressao::{fila_da_loja, impressora_da_estacao};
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

async fn loja_do_ze() -> laravel::Result<i64> {
    Ok(na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM lojas WHERE nome = 'Lancheria do Zé'")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("loja"))
}

async fn categoria(loja: i64, nome: &str) -> laravel::Result<i64> {
    let nome = nome.to_string();
    Ok(em_loja(loja, async |tx| {
        db::query!(tx, "SELECT id FROM categorias WHERE nome = {nome}")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("categoria"))
}

async fn impressora(app: &Application, sessao: &TestResponse, loja: i64, nome: &str) -> laravel::Result<i64> {
    app.post("/impressoras")
        .with_cookies_from(sessao)
        .json(&json!({ "nome": nome, "conexao": "rede", "endereco": "192.168.0.50", "largura_mm": 80 }))
        .await
        .assert_redirect_to("/impressoras");
    let nome = nome.to_string();
    Ok(em_loja(loja, async |tx| {
        db::query!(tx, "SELECT id FROM impressoras WHERE nome = {nome}")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("impressora"))
}

async fn estacao(
    app: &Application,
    sessao: &TestResponse,
    loja: i64,
    nome: &str,
    impressora: Option<i64>,
    padrao: bool,
) -> laravel::Result<i64> {
    app.post("/estacoes")
        .with_cookies_from(sessao)
        .json(&json!({ "nome": nome, "impressora_id": impressora, "padrao": padrao }))
        .await
        .assert_redirect_to("/impressoras");
    let nome = nome.to_string();
    Ok(em_loja(loja, async |tx| {
        db::query!(tx, "SELECT id FROM estacoes WHERE nome = {nome}")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("estação"))
}

async fn ligar_categoria(app: &Application, sessao: &TestResponse, categoria: i64, estacao: i64) {
    app.put(&format!("/categorias/{categoria}/estacao"))
        .with_cookies_from(sessao)
        .json(&json!({ "estacao_id": estacao }))
        .await
        .assert_redirect_to("/impressoras");
}

/// Abre o caixa A1B2 e confirma uma venda com X-Burger (Lanches), Batata frita (Porções) e Refrigerante
/// lata (Bebidas); o X-Burger leva observação.
async fn vender(app: &Application, sessao: &TestResponse, loja: i64, mesa: Option<&str>) -> laravel::Result<()> {
    app.post("/caixas")
        .with_cookies_from(sessao)
        .json(&json!({ "aparelho": "A1B2", "valor_inicial_centavos": 10000 }))
        .await
        .assert_redirect_to("/caixa");
    let catalogo = app.get("/sync/catalogo").with_cookies_from(sessao).await.json();
    let produto = |nome: &str| -> Value {
        catalogo["produtos"]
            .as_array()
            .unwrap()
            .iter()
            .find(|produto| produto["nome"] == nome)
            .unwrap()
            .clone()
    };
    let (lanche, batata, refri) = (
        produto("X-Burger"),
        produto("Batata frita"),
        produto("Refrigerante lata"),
    );
    let preco = |produto: &Value| produto["preco_centavos"].as_i64().unwrap();
    let total = preco(&lanche) + preco(&batata) + 2 * preco(&refri);
    let resposta = app
        .post("/sync/eventos")
        .with_cookies_from(sessao)
        .json(&json!({ "eventos": [{
            "id": "7a1b2c3d-0000-4000-8000-000000000043",
            "loja": loja,
            "tipo": "venda_criada",
            "aparelho": "A1B2",
            "sequencia": 1,
            "criado_em": "2026-12-08T19:00:00-03:00",
            "dados": {
                "numero": "A1B2-0001",
                "catalogo_versao": catalogo["versao"],
                "total_centavos": total,
                "mesa_ou_comanda": mesa,
                "itens": [
                    { "produto_id": lanche["id"], "quantidade": 1, "preco_centavos": preco(&lanche), "observacao": "sem cebola" },
                    { "produto_id": batata["id"], "quantidade": 1, "preco_centavos": preco(&batata) },
                    { "produto_id": refri["id"], "quantidade": 2, "preco_centavos": preco(&refri) },
                ],
            },
        }] }))
        .await;
    resposta.assert_ok();
    assert_eq!(resposta.json()[0]["estado"], "confirmado", "{:?}", resposta.json());
    Ok(())
}

/// Comandas da cozinha: (estação, conteúdo), pela estação.
async fn comandas(loja: i64) -> laravel::Result<Vec<(Option<String>, String)>> {
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT e.nome, d.conteudo FROM documentos_impressao d LEFT JOIN estacoes e ON e.id = d.estacao_id
             WHERE d.tipo = 'comanda_cozinha' ORDER BY e.nome NULLS FIRST"
        )
        .select_as::<(Option<String>, String)>()
        .await
    })
    .await
}

// CA1: a separação começa desligada; desligada, sai uma comanda única com todos os itens, mesmo com
// estações cadastradas.
#[laravel::test]
async fn separacao_desligada_sai_comanda_unica(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = loja_do_ze().await?;
    let ze = entrar(&app, "proprietario@lancheriadoze.test").await;
    app.get("/impressoras")
        .with_cookies_from(&ze)
        .await
        .assert_inertia()
        .equals("separar_por_estacao", false);
    let chapa = estacao(&app, &ze, loja, "Chapa", None, false).await?;
    ligar_categoria(&app, &ze, categoria(loja, "Lanches").await?, chapa).await;

    vender(&app, &ze, loja, None).await?;
    let comandas = comandas(loja).await?;
    assert_eq!(comandas.len(), 1, "{comandas:?}");
    assert_eq!(comandas[0].0, None);
    for texto in [
        "COZINHA - Pedido A1B2-0001",
        "1x X-Burger",
        "1x Batata frita",
        "2x Refrigerante lata",
    ] {
        assert!(comandas[0].1.contains(texto), "{texto} em {}", comandas[0].1);
    }
    Ok(())
}

// CA2, CA3 e CA4: ligada, cada estação recebe só os itens das suas categorias; Bebidas, sem estação,
// vai para a padrão; Chapa e Fritadeira dividem a mesma impressora; a comanda traz estação, pedido,
// mesa/comanda e observação.
#[laravel::test]
async fn cada_estacao_recebe_so_os_seus_itens(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = loja_do_ze().await?;
    let ze = entrar(&app, "proprietario@lancheriadoze.test").await;
    let termica = impressora(&app, &ze, loja, "Térmica da cozinha").await?;
    let balcao = impressora(&app, &ze, loja, "Térmica do balcão").await?;
    let montagem = estacao(&app, &ze, loja, "Montagem", Some(balcao), true).await?;
    let chapa = estacao(&app, &ze, loja, "Chapa", Some(termica), false).await?;
    let fritadeira = estacao(&app, &ze, loja, "Fritadeira", Some(termica), false).await?;
    ligar_categoria(&app, &ze, categoria(loja, "Lanches").await?, chapa).await;
    ligar_categoria(&app, &ze, categoria(loja, "Porções").await?, fritadeira).await;
    app.put("/separacao-por-estacao")
        .with_cookies_from(&ze)
        .json(&json!({ "separar": true }))
        .await
        .assert_redirect_to("/impressoras");

    vender(&app, &ze, loja, Some("Mesa 4")).await?;
    let comandas = comandas(loja).await?;
    let nomes: Vec<_> = comandas.iter().map(|(estacao, _)| estacao.clone().unwrap()).collect();
    assert_eq!(nomes, ["Chapa", "Fritadeira", "Montagem"]);
    let (chapa_txt, fritadeira_txt, montagem_txt) = (&comandas[0].1, &comandas[1].1, &comandas[2].1);
    assert_eq!(
        chapa_txt,
        "CHAPA - Pedido A1B2-0001\nMesa/comanda: Mesa 4\n1x X-Burger\n   Obs.: sem cebola"
    );
    assert_eq!(
        fritadeira_txt,
        "FRITADEIRA - Pedido A1B2-0001\nMesa/comanda: Mesa 4\n1x Batata frita"
    );
    assert_eq!(
        montagem_txt,
        "MONTAGEM - Pedido A1B2-0001\nMesa/comanda: Mesa 4\n2x Refrigerante lata"
    );

    let (impressora_da_chapa, impressora_da_fritadeira, impressora_da_montagem) = em_loja(loja, async |tx| {
        Ok((
            impressora_da_estacao(tx, chapa).await?.map(|(id, ..)| id),
            impressora_da_estacao(tx, fritadeira).await?.map(|(id, ..)| id),
            impressora_da_estacao(tx, montagem).await?.map(|(id, ..)| id),
        ))
    })
    .await?;
    assert_eq!(impressora_da_chapa, Some(termica));
    assert_eq!(
        impressora_da_fritadeira,
        Some(termica),
        "duas estações na mesma impressora"
    );
    assert_eq!(impressora_da_montagem, Some(balcao));
    assert_eq!(
        fila_da_loja(loja)
            .await?
            .iter()
            .filter(|doc| doc.tipo == "comanda_cozinha")
            .count(),
        3
    );
    Ok(())
}

// CA5 e erro: estação sem impressora segura a comanda na fila (o agente não a recebe) até ganhar uma.
#[laravel::test]
async fn estacao_sem_impressora_segura_a_comanda(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = loja_do_ze().await?;
    let ze = entrar(&app, "proprietario@lancheriadoze.test").await;
    let termica = impressora(&app, &ze, loja, "Térmica da cozinha").await?;
    estacao(&app, &ze, loja, "Montagem", Some(termica), true).await?;
    let chapa = estacao(&app, &ze, loja, "Chapa", None, false).await?;
    ligar_categoria(&app, &ze, categoria(loja, "Lanches").await?, chapa).await;
    app.put("/separacao-por-estacao")
        .with_cookies_from(&ze)
        .json(&json!({ "separar": true }))
        .await
        .assert_redirect_to("/impressoras");

    vender(&app, &ze, loja, None).await?;
    let na_fila = |documentos: Vec<app::impressao::DocumentoParaImprimir>| {
        documentos
            .into_iter()
            .filter(|doc| doc.tipo == "comanda_cozinha")
            .map(|doc| doc.conteudo.lines().next().unwrap().to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(na_fila(fila_da_loja(loja).await?), ["MONTAGEM - Pedido A1B2-0001"]);
    let pendente = em_loja(loja, async |tx| {
        db::query!(tx, "SELECT estado FROM documentos_impressao WHERE estacao_id = {chapa}")
            .scalar::<String>()
            .await
    })
    .await?;
    assert_eq!(pendente.as_deref(), Some("pendente"));

    app.put(&format!("/estacoes/{chapa}"))
        .with_cookies_from(&ze)
        .json(&json!({ "nome": "Chapa", "impressora_id": termica, "padrao": false }))
        .await
        .assert_redirect_to("/impressoras");
    let mut liberadas = na_fila(fila_da_loja(loja).await?);
    liberadas.sort();
    assert_eq!(liberadas, ["CHAPA - Pedido A1B2-0001", "MONTAGEM - Pedido A1B2-0001"]);
    Ok(())
}

// Ligar a separação exige estação; a estação padrão é única; categoria não aceita estação de outra
// loja; só quem cuida das impressoras altera.
#[laravel::test]
async fn regras_das_estacoes(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = loja_do_ze().await?;
    let ze = entrar(&app, "proprietario@lancheriadoze.test").await;
    app.put("/separacao-por-estacao")
        .with_cookies_from(&ze)
        .json(&json!({ "separar": true }))
        .await
        .assert_invalid_messages(&[("separar", "Cadastre uma estação antes de ligar a separação.")]);

    let montagem = estacao(&app, &ze, loja, "Montagem", None, false).await?;
    let chapa = estacao(&app, &ze, loja, "Chapa", None, true).await?;
    let padroes = em_loja(loja, async |tx| {
        db::query!(tx, "SELECT id FROM estacoes WHERE padrao")
            .select_as::<(i64,)>()
            .await
    })
    .await?;
    assert_eq!(
        padroes,
        vec![(chapa,)],
        "a primeira vira padrão e marcar outra desmarca a anterior"
    );
    assert_ne!(montagem, chapa);

    let outra_loja = comum::criar_loja("Hamburgueria Centro").await?.id;
    let de_fora = em_loja(outra_loja, async |tx| {
        db::query!(
            tx,
            "INSERT INTO estacoes (tenant_id, nome, padrao, created_at, updated_at)
             VALUES ({outra_loja}, 'Chapa de fora', true, now(), now()) RETURNING id"
        )
        .scalar::<i64>()
        .await
    })
    .await?
    .unwrap();
    let lanches = categoria(loja, "Lanches").await?;
    app.put(&format!("/categorias/{lanches}/estacao"))
        .with_cookies_from(&ze)
        .json(&json!({ "estacao_id": de_fora }))
        .await
        .assert_invalid_messages(&[("estacao_id", "Escolha uma estação desta loja.")]);

    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    app.post("/estacoes")
        .with_cookies_from(&vendedor)
        .json(&json!({ "nome": "Pia", "padrao": false }))
        .await
        .assert_forbidden();
    app.put("/separacao-por-estacao")
        .with_cookies_from(&vendedor)
        .json(&json!({ "separar": false }))
        .await
        .assert_forbidden();
    Ok(())
}

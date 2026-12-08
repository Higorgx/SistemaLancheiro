// H61: conflitos visíveis antes de retomar (RF-23 CA6, arquitetura 8.6). Venda feita com o catálogo
// antigo é aceita pelo catálogo usado e marcada para revisão; evento recusado por permissão fica em
// `conflito`, visível para Gerente e Proprietário. A comparação em si tem teste de unidade em
// src/vendas.rs.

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

async fn enviar(app: &Application, sessao: &TestResponse, evento: Value) -> Value {
    let resposta = app
        .post("/sync/eventos")
        .with_cookies_from(sessao)
        .json(&json!({ "eventos": [evento] }))
        .await;
    resposta.assert_ok();
    resposta.json()[0].clone()
}

fn venda(id: &str, loja: i64, sequencia: i64, versao: &Value, produto: i64, preco: i64) -> Value {
    json!({
        "id": id, "loja": loja, "tipo": "venda_criada", "aparelho": "A1B2", "sequencia": sequencia,
        "criado_em": "2026-12-08T12:00:00-03:00",
        "dados": { "numero": format!("A1B2-{sequencia:04}"), "catalogo_versao": versao, "total_centavos": preco,
                   "itens": [{ "produto_id": produto, "quantidade": 1, "preco_centavos": preco }] },
    })
}

async fn revisao(loja: i64, uuid: &str) -> laravel::Result<Option<String>> {
    let uuid = uuid.to_string();
    Ok(em_loja(loja, async move |tx| {
        db::query!(tx, "SELECT revisao FROM vendas WHERE uuid = {uuid}::uuid")
            .select_as::<(Option<String>,)>()
            .await
    })
    .await?
    .into_iter()
    .next()
    .expect("venda gravada")
    .0)
}

// CA1 e CA2: preço mudado ou produto desativado durante a queda; a venda é aceita pelo catálogo usado e
// marcada para revisão, que aparece na tela Vendas. Venda com o catálogo de agora não é marcada.
#[laravel::test]
async fn venda_com_catalogo_antigo_e_aceita_e_marcada_para_revisao(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let catalogo = app.get("/sync/catalogo").with_cookies_from(&vendedor).await.json();
    let versao = catalogo["versao"].clone();
    let id_de = |nome: &str| {
        catalogo["produtos"]
            .as_array()
            .unwrap()
            .iter()
            .find(|produto| produto["nome"] == nome)
            .and_then(|produto| produto["id"].as_i64())
            .unwrap()
    };
    let (refri, pudim) = (id_de("Refrigerante lata"), id_de("Pudim"));

    // Sem mudança no catálogo: nada a revisar.
    let primeira = "0195f4a0-0000-7000-8000-000000610001";
    let resultado = enviar(&app, &vendedor, venda(primeira, ze, 1, &versao, refri, 700)).await;
    assert_eq!(resultado["estado"], "confirmado");
    assert_eq!(revisao(ze, primeira).await?, None);

    // Durante a queda, o refrigerante passa a R$ 8,00 e o pudim é desativado.
    em_loja(ze, async |tx| {
        db::query!(tx, "UPDATE produtos SET preco_centavos = 800 WHERE id = {refri}")
            .update()
            .await?;
        db::query!(tx, "UPDATE produtos SET disponivel = false WHERE id = {pudim}")
            .update()
            .await
    })
    .await?;

    // CA1: vale o preço do catálogo usado (R$ 7,00), com a venda marcada.
    let preco_antigo = "0195f4a0-0000-7000-8000-000000610002";
    let resultado = enviar(&app, &vendedor, venda(preco_antigo, ze, 2, &versao, refri, 700)).await;
    assert_eq!(resultado["estado"], "confirmado");
    let texto = revisao(ze, preco_antigo).await?.expect("marcada");
    assert!(
        texto.starts_with("Preço de Refrigerante lata mudou: a venda usou R$ 7,00 (versão "),
        "{texto}"
    );
    assert!(texto.ends_with("agora é R$ 8,00."), "{texto}");
    let total = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "SELECT total_centavos FROM vendas WHERE uuid = '0195f4a0-0000-7000-8000-000000610002'"
        )
        .scalar::<i64>()
        .await
    })
    .await?;
    assert_eq!(total, Some(700));

    // CA2: produto desativado durante a queda; a venda é aceita e marcada.
    let desativado = "0195f4a0-0000-7000-8000-000000610003";
    let resultado = enviar(&app, &vendedor, venda(desativado, ze, 3, &versao, pudim, 1000)).await;
    assert_eq!(resultado["estado"], "confirmado");
    let texto = revisao(ze, desativado).await?.expect("marcada");
    assert!(texto.starts_with("Pudim foi desativado depois da versão "), "{texto}");

    // Com o catálogo de agora, a mesma venda não é marcada.
    let novo = app.get("/sync/catalogo").with_cookies_from(&vendedor).await.json();
    let atual = "0195f4a0-0000-7000-8000-000000610004";
    let resultado = enviar(&app, &vendedor, venda(atual, ze, 4, &novo["versao"], refri, 800)).await;
    assert_eq!(resultado["estado"], "confirmado");
    assert_eq!(revisao(ze, atual).await?, None);

    // A tela Vendas mostra a marca na lista e na venda.
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    let pagina = app.get("/vendas").with_cookies_from(&gerente).await.assert_inertia();
    pagina.component("Vendas/Index").has_count("vendas", 4);
    let revisoes: Vec<bool> = pagina
        .prop("vendas")
        .and_then(Value::as_array)
        .unwrap()
        .iter()
        .map(|venda| venda["revisao"].is_string())
        .collect();
    // Da mais nova para a mais antiga: catálogo atual, desativado, preço antigo, sem mudança.
    assert_eq!(revisoes, [false, true, true, false]);
    Ok(())
}

// CA3: o movimento de caixa de quem perdeu a permissão de operar caixa fica em `conflito`, com o
// motivo; Gerente e Proprietário veem na tela Vendas, o vendedor não. O reenvio devolve o mesmo
// conflito, sem efeito.
#[laravel::test]
async fn evento_recusado_por_permissao_fica_em_conflito_visivel(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let bruno = na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM users WHERE email = 'vendedor@lancheriadoze.test'")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("vendedor");
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    em_loja(ze, async |tx| {
        let perfil = db::query!(
            tx,
            "INSERT INTO perfis (tenant_id, nome, permissoes, created_at, updated_at)
             VALUES ({ze}, 'Só vende', '[\"vendas_criar\"]', now(), now()) RETURNING id"
        )
        .scalar::<i64>()
        .await?;
        db::query!(
            tx,
            "UPDATE vinculos_loja_usuario SET perfil_id = {perfil}, updated_at = now() WHERE usuario_id = {bruno}"
        )
        .update()
        .await
    })
    .await?;

    let sangria = json!({
        "id": "0195f4a0-0000-7000-8000-000000610010", "loja": ze, "tipo": "movimento_caixa", "aparelho": "A1B2",
        "sequencia": 9, "criado_em": "2026-12-08T13:00:00-03:00",
        "dados": { "tipo": "sangria", "valor_centavos": 1000, "motivo": "Troco" },
    });
    for _ in 0..2 {
        let resultado = enviar(&app, &vendedor, sangria.clone()).await;
        assert_eq!(resultado["estado"], "conflito");
        assert_eq!(resultado["motivo"], "Sem permissão para operar caixa.");
    }
    let movimentos = em_loja(ze, async |tx| {
        db::query!(tx, "SELECT count(*) FROM movimentos_do_caixa")
            .scalar::<i64>()
            .await
    })
    .await?;
    assert_eq!(movimentos, Some(0));

    for email in ["gerente@lancheriadoze.test", "proprietario@lancheriadoze.test"] {
        let sessao = entrar(&app, email).await;
        app.get("/vendas")
            .with_cookies_from(&sessao)
            .await
            .assert_inertia()
            .has_count("conflitos", 1)
            .equals("conflitos.0.id", "0195f4a0-0000-7000-8000-000000610010")
            .equals("conflitos.0.tipo", "movimento_caixa")
            .equals("conflitos.0.usuario", "Bruno Lima")
            .equals("conflitos.0.aparelho", "A1B2")
            .equals("conflitos.0.motivo", "Sem permissão para operar caixa.");
    }
    app.get("/vendas")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .equals("conflitos", Value::Null);

    // O conflito é da loja: o Proprietário da outra loja não vê.
    let centro = entrar(&app, "proprietario@hamburgueriacentro.test").await;
    app.get("/vendas")
        .with_cookies_from(&centro)
        .await
        .assert_inertia()
        .has_count("conflitos", 0);
    Ok(())
}

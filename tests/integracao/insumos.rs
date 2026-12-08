// H52: insumos e ficha técnica (RF-13, RF-12). Proprietário e Gerente cadastram; o contador consulta;
// o vendedor não acessa. Saldo e custo médio nascem zerados (D-46).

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

async fn enviar(app: &Application, sessao: &TestResponse, metodo: &str, url: &str, dados: Value) -> TestResponse {
    let pedido = match metodo {
        "PUT" => app.put(url),
        _ => app.post(url),
    };
    pedido
        .with_cookies_from(sessao)
        .header("referer", "/insumos")
        .json(&dados)
        .await
}

async fn criar_insumo(loja: i64, nome: &str, unidade: &str) -> laravel::Result<i64> {
    let (nome, unidade) = (nome.to_string(), unidade.to_string());
    Ok(em_loja(loja, async move |tx| {
        db::query!(
            tx,
            "INSERT INTO insumos (tenant_id, nome, unidade, created_at, updated_at)
             VALUES ({loja}, {nome}, {unidade}, now(), now()) RETURNING id"
        )
        .scalar::<i64>()
        .await
    })
    .await?
    .expect("insumo"))
}

async fn id_de(loja: i64, sql_nome: &'static str, nome: &str) -> laravel::Result<i64> {
    let nome = nome.to_string();
    Ok(em_loja(loja, async move |tx| {
        let linhas = match sql_nome {
            "produto" => {
                db::query!(tx, "SELECT id FROM produtos WHERE nome = {nome}")
                    .scalar::<i64>()
                    .await?
            }
            _ => {
                db::query!(tx, "SELECT id FROM opcoes WHERE nome = {nome}")
                    .scalar::<i64>()
                    .await?
            }
        };
        Ok(linhas)
    })
    .await?
    .expect("id"))
}

async fn ficha(loja: i64) -> laravel::Result<Vec<(Option<i64>, Option<i64>, String, String)>> {
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT f.produto_id, f.opcao_id, i.nome, f.quantidade::text FROM itens_da_ficha f
             JOIN insumos i ON i.id = f.insumo_id ORDER BY f.id"
        )
        .select_as::<(Option<i64>, Option<i64>, String, String)>()
        .await
    })
    .await
}

// CA1: insumo tem nome, unidade, custo médio, saldo e estoque mínimo; dado inválido não salva; só
// Proprietário e Gerente cadastram; o contador consulta; o vendedor não acessa.
#[laravel::test]
async fn insumo_tem_nome_unidade_custo_saldo_e_minimo(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;

    enviar(
        &app,
        &gerente,
        "POST",
        "/insumos",
        json!({ "nome": " Pão de hambúrguer ", "unidade": "un", "minimo": "20" }),
    )
    .await
    .assert_redirect_to("/insumos");
    enviar(
        &app,
        &gerente,
        "POST",
        "/insumos",
        json!({ "nome": "Carne moída", "unidade": "kg", "minimo": "2,5" }),
    )
    .await
    .assert_redirect_to("/insumos");
    app.get("/insumos")
        .with_cookies_from(&gerente)
        .await
        .assert_inertia()
        .component("Insumos/Index")
        .has_count("insumos", 2)
        .equals("insumos.0.nome", "Carne moída")
        .equals("insumos.0.unidade", "kg")
        .equals("insumos.0.custo_medio_centavos", 0)
        .equals("insumos.0.saldo_milesimos", 0)
        .equals("insumos.0.minimo_milesimos", 2500)
        .equals("insumos.1.nome", "Pão de hambúrguer")
        .equals("insumos.1.minimo_milesimos", 20000)
        .equals("pode_editar", true);

    enviar(
        &app,
        &gerente,
        "POST",
        "/insumos",
        json!({ "nome": "", "unidade": "kg" }),
    )
    .await
    .assert_invalid_messages(&[("nome", "Informe o nome do insumo.")]);
    enviar(
        &app,
        &gerente,
        "POST",
        "/insumos",
        json!({ "nome": "Queijo", "unidade": "caixa" }),
    )
    .await
    .assert_invalid_messages(&[("unidade", "Escolha a unidade.")]);
    enviar(
        &app,
        &gerente,
        "POST",
        "/insumos",
        json!({ "nome": "Queijo", "unidade": "kg", "minimo": "-1" }),
    )
    .await
    .assert_invalid_messages(&[("minimo", "Quantidade inválida: use números, como 2 ou 0,150.")]);
    enviar(
        &app,
        &gerente,
        "POST",
        "/insumos",
        json!({ "nome": "carne MOÍDA", "unidade": "kg" }),
    )
    .await
    .assert_invalid_messages(&[("nome", "Já existe um insumo com esse nome.")]);

    let carne = id_de_insumo(ze, "Carne moída").await?;
    enviar(
        &app,
        &gerente,
        "PUT",
        &format!("/insumos/{carne}"),
        json!({ "nome": "Carne bovina moída", "minimo": "3" }),
    )
    .await
    .assert_redirect_to("/insumos");
    let (nome, unidade, minimo) = em_loja(ze, async |tx| {
        db::query!(tx, "SELECT nome, unidade, minimo::text FROM insumos WHERE id = {carne}")
            .select_as::<(String, String, String)>()
            .await
    })
    .await?
    .remove(0);
    assert_eq!(
        (nome.as_str(), unidade.as_str(), minimo.as_str()),
        ("Carne bovina moída", "kg", "3.000")
    );

    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    app.get("/insumos")
        .with_cookies_from(&vendedor)
        .await
        .assert_forbidden();
    enviar(
        &app,
        &vendedor,
        "POST",
        "/insumos",
        json!({ "nome": "Alface", "unidade": "un" }),
    )
    .await
    .assert_forbidden();
    let contador = entrar(&app, "contador@lancheiro.test").await;
    let contador = app
        .post("/lojas/ativa")
        .with_cookies_from(&contador)
        .form([("loja_id", ze.to_string())])
        .await;
    app.get("/insumos")
        .with_cookies_from(&contador)
        .await
        .assert_inertia()
        .has_count("insumos", 2)
        .equals("pode_editar", false);
    enviar(
        &app,
        &contador,
        "POST",
        "/insumos",
        json!({ "nome": "Alface", "unidade": "un" }),
    )
    .await
    .assert_forbidden();

    let dono_do_centro = entrar(&app, "proprietario@hamburgueriacentro.test").await;
    enviar(
        &app,
        &dono_do_centro,
        "PUT",
        &format!("/insumos/{carne}"),
        json!({ "nome": "Invasão", "minimo": "1" }),
    )
    .await
    .assert_not_found();
    assert_eq!(id_de_insumo(ze, "Carne bovina moída").await?, carne);
    Ok(())
}

async fn id_de_insumo(loja: i64, nome: &str) -> laravel::Result<i64> {
    let nome = nome.to_string();
    Ok(em_loja(loja, async move |tx| {
        db::query!(tx, "SELECT id FROM insumos WHERE nome = {nome}")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("insumo"))
}

// CA2: produto e opção têm ficha técnica com insumo e quantidade; a lista salva substitui a anterior;
// quantidade zero, insumo repetido ou de outra loja não salvam.
#[laravel::test]
async fn produto_e_opcao_tem_ficha_tecnica(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let centro = loja("Hamburgueria Centro").await?;
    let pao = criar_insumo(ze, "Pão", "un").await?;
    let carne = criar_insumo(ze, "Carne", "kg").await?;
    let bacon = criar_insumo(ze, "Bacon em fatias", "g").await?;
    let de_fora = criar_insumo(centro, "Pão do Centro", "un").await?;
    let x_salada = id_de(ze, "produto", "X-Salada").await?;
    let opcao_bacon = id_de(ze, "opcao", "Bacon").await?;
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    let url = format!("/produtos/{x_salada}/ficha-tecnica");

    enviar(
        &app,
        &dono,
        "PUT",
        &url,
        json!({ "itens": [
            { "insumo_id": pao, "quantidade": "1" },
            { "insumo_id": carne, "quantidade": "0,150" },
        ]}),
    )
    .await
    .assert_redirect_to(&format!("/produtos/{x_salada}/editar"));
    enviar(
        &app,
        &dono,
        "PUT",
        &format!("/opcoes/{opcao_bacon}/ficha-tecnica"),
        json!({ "itens": [{ "insumo_id": bacon, "quantidade": "30" }] }),
    )
    .await
    .assert_redirect_to(&format!("/produtos/{x_salada}/editar"));
    assert_eq!(
        ficha(ze).await?,
        vec![
            (Some(x_salada), None, "Pão".into(), "1.000".into()),
            (Some(x_salada), None, "Carne".into(), "0.150".into()),
            (None, Some(opcao_bacon), "Bacon em fatias".into(), "30.000".into()),
        ]
    );
    app.get(&format!("/produtos/{x_salada}/editar"))
        .with_cookies_from(&dono)
        .await
        .assert_inertia()
        .has_count("fichas", 3)
        .equals("fichas.1.quantidade_milesimos", 150)
        .equals("fichas.2.opcao_id", opcao_bacon)
        .has_count("insumos", 3)
        .equals("pode_editar_ficha", true);

    // Salvar de novo substitui a lista do produto e não mexe na da opção.
    enviar(
        &app,
        &dono,
        "PUT",
        &url,
        json!({ "itens": [{ "insumo_id": carne, "quantidade": "0,180" }] }),
    )
    .await
    .assert_redirect_to(&format!("/produtos/{x_salada}/editar"));
    assert_eq!(
        ficha(ze).await?,
        vec![
            (None, Some(opcao_bacon), "Bacon em fatias".into(), "30.000".into()),
            (Some(x_salada), None, "Carne".into(), "0.180".into()),
        ]
    );

    for (itens, mensagem) in [
        (
            json!([{ "insumo_id": carne, "quantidade": "0" }]),
            "A quantidade de cada insumo precisa ser maior que zero.",
        ),
        (
            json!([{ "insumo_id": carne, "quantidade": "1" }, { "insumo_id": carne, "quantidade": "2" }]),
            "Cada insumo entra uma vez na ficha; some as quantidades.",
        ),
        (
            json!([{ "insumo_id": de_fora, "quantidade": "1" }]),
            "Escolha insumos desta loja.",
        ),
        (
            json!([{ "insumo_id": pao, "quantidade": "abc" }]),
            "Quantidade inválida: use números, como 2 ou 0,150.",
        ),
    ] {
        enviar(&app, &dono, "PUT", &url, json!({ "itens": itens }))
            .await
            .assert_invalid_messages(&[("itens", mensagem)]);
    }
    assert_eq!(ficha(ze).await?.len(), 2, "nada mudou com dado inválido");

    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    enviar(&app, &vendedor, "PUT", &url, json!({ "itens": [] }))
        .await
        .assert_forbidden();
    let dono_do_centro = entrar(&app, "proprietario@hamburgueriacentro.test").await;
    enviar(&app, &dono_do_centro, "PUT", &url, json!({ "itens": [] }))
        .await
        .assert_not_found();
    assert_eq!(ficha(ze).await?.len(), 2);

    // Mesmo com SQL direto, a ficha não usa insumo de outra loja (chave composta).
    let erro = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "INSERT INTO itens_da_ficha (tenant_id, produto_id, insumo_id, quantidade, created_at, updated_at)
             VALUES ({ze}, {x_salada}, {de_fora}, 1, now(), now())"
        )
        .insert()
        .await
    })
    .await
    .expect_err("insumo de outra loja");
    assert!(db::is_foreign_key_violation(&erro), "{erro}");
    Ok(())
}

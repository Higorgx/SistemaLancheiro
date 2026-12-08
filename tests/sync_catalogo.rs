// H30: catálogo versionado para o PDV guardar no aparelho (RF-03 CA4, RF-23, D-07).

mod comum;

use app::seeders::{CATEGORIAS_DO_ZE, PRODUTOS_DO_ZE, SENHA_DEMONSTRACAO};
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
    Ok(na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM lojas WHERE nome = {nome}")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("loja"))
}

async fn versao(loja: i64) -> laravel::Result<i64> {
    Ok(em_loja(loja, async |tx| {
        db::query!(tx, "SELECT versao FROM versoes_do_catalogo")
            .scalar::<i64>()
            .await
    })
    .await?
    .unwrap_or(0))
}

async fn id_de(loja: i64, sql: &'static str, nome: &str) -> laravel::Result<i64> {
    let nome = nome.to_string();
    Ok(em_loja(loja, async |tx| tx.query(sql).bind(nome).scalar::<i64>().await)
        .await?
        .expect("id"))
}

async fn catalogo(app: &Application, sessao: &TestResponse, versao: Option<i64>) -> TestResponse {
    let url = match versao {
        Some(versao) => format!("/sync/catalogo?versao={versao}"),
        None => "/sync/catalogo".to_string(),
    };
    app.get(&url).with_cookies_from(sessao).await
}

fn nomes(catalogo: &Value, chave: &str) -> Vec<String> {
    catalogo[chave]
        .as_array()
        .expect(chave)
        .iter()
        .map(|item| item["nome"].as_str().expect("nome").to_string())
        .collect()
}

// CA1: cada alteração de categoria, produto, grupo, opção e item de combo aumenta a versão da loja.
#[laravel::test]
async fn toda_alteracao_de_catalogo_aumenta_a_versao(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let centro = loja("Hamburgueria Centro").await?;
    let lanches = id_de(ze, "SELECT id FROM categorias WHERE nome = $1", "Lanches").await?;
    let x_burger = id_de(ze, "SELECT id FROM produtos WHERE nome = $1", "X-Burger").await?;
    let combo = id_de(ze, "SELECT id FROM produtos WHERE nome = $1", "Combo X-Burger").await?;
    let x_salada = id_de(ze, "SELECT id FROM produtos WHERE nome = $1", "X-Salada").await?;
    let bacon = id_de(ze, "SELECT id FROM opcoes WHERE nome = $1", "Bacon").await?;
    let adicionais = id_de(ze, "SELECT id FROM grupos_de_opcoes WHERE nome = $1", "Adicionais").await?;
    let sessao = entrar(&app, "proprietario@lancheriadoze.test").await;

    let mut anterior = versao(ze).await?;
    assert!(anterior > 0, "o cardápio de demonstração já mudou o catálogo");
    let centro_antes = versao(centro).await?;

    let sobremesas = id_de(ze, "SELECT id FROM categorias WHERE nome = $1", "Sobremesas").await?;
    let alteracoes = [
        (
            "produto criado",
            "POST",
            "/produtos".to_string(),
            json!({ "categoria_id": lanches, "nome": "X-Tudo", "preco_centavos": 3900, "disponivel": true }),
        ),
        (
            "categorias reordenadas",
            "PUT",
            "/categorias/ordem".to_string(),
            json!({ "ids": [sobremesas] }),
        ),
        (
            "categoria criada",
            "POST",
            "/categorias".to_string(),
            json!({ "nome": "Açaí" }),
        ),
        (
            "categoria renomeada",
            "PUT",
            format!("/categorias/{lanches}"),
            json!({ "nome": "Sanduíches" }),
        ),
        (
            "produto alterado",
            "PUT",
            format!("/produtos/{x_burger}"),
            json!({ "categoria_id": lanches, "nome": "X-Burger", "preco_centavos": 2600, "disponivel": true }),
        ),
        (
            "grupo e opção criados",
            "POST",
            format!("/produtos/{x_burger}/grupos"),
            json!({ "nome": "Pão", "minimo": 0, "maximo": 1, "opcoes": [{ "nome": "Australiano", "preco_centavos": 200 }] }),
        ),
        (
            "opção alterada",
            "PUT",
            format!("/grupos-de-opcoes/{adicionais}"),
            json!({ "nome": "Adicionais", "minimo": 0, "maximo": 3, "opcoes": [
                { "id": bacon, "nome": "Bacon", "preco_centavos": 500 },
            ] }),
        ),
        (
            "itens do combo trocados",
            "PUT",
            format!("/produtos/{combo}/itens-do-combo"),
            json!({ "itens": [{ "produto_id": x_salada, "quantidade": 1 }] }),
        ),
    ];
    for (o_que, metodo, url, corpo) in alteracoes {
        let resposta = match metodo {
            "POST" => app.post(&url).with_cookies_from(&sessao).json(&corpo).await,
            _ => app.put(&url).with_cookies_from(&sessao).json(&corpo).await,
        };
        resposta.assert_redirect();
        let agora = versao(ze).await?;
        assert!(agora > anterior, "{o_que}: versão {agora} não passou de {anterior}");
        anterior = agora;
    }

    let acai = id_de(ze, "SELECT id FROM categorias WHERE nome = $1", "Açaí").await?;
    app.delete(&format!("/categorias/{acai}"))
        .with_cookies_from(&sessao)
        .await
        .assert_redirect();
    let agora = versao(ze).await?;
    assert!(agora > anterior, "categoria excluída");
    anterior = agora;

    // Excluir o grupo leva as opções junto, em cascata.
    let pao = id_de(ze, "SELECT id FROM grupos_de_opcoes WHERE nome = $1", "Pão").await?;
    app.delete(&format!("/grupos-de-opcoes/{pao}"))
        .with_cookies_from(&sessao)
        .await
        .assert_redirect();
    assert!(versao(ze).await? > anterior, "grupo excluído com as opções");

    // Só a opção muda, sem tocar no grupo: o gatilho da própria tabela de opções sobe a versão.
    anterior = versao(ze).await?;
    em_loja(ze, async |tx| {
        db::query!(tx, "UPDATE opcoes SET preco_centavos = 450 WHERE id = {bacon}")
            .update()
            .await
    })
    .await?;
    assert!(versao(ze).await? > anterior, "opção alterada sozinha");

    // A versão é por loja: mexer no Zé não muda a do Centro.
    assert_eq!(versao(centro).await?, centro_antes);

    Ok(())
}

// CA2: catálogo completo quando a loja tem versão mais nova que a do aparelho; 204 quando não tem.
#[laravel::test]
async fn catalogo_completo_so_quando_ha_versao_mais_nova(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let atual = versao(ze).await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;

    for do_aparelho in [None, Some(0), Some(atual - 1)] {
        let resposta = catalogo(&app, &vendedor, do_aparelho).await;
        resposta.assert_ok();
        let completo = resposta.json();
        assert_eq!(completo["versao"], json!(atual));
        assert_eq!(nomes(&completo, "categorias"), CATEGORIAS_DO_ZE);
        assert_eq!(nomes(&completo, "produtos").len(), PRODUTOS_DO_ZE.len() + 1);
        assert!(nomes(&completo, "produtos").contains(&"Combo X-Burger".to_string()));
        // X-Salada (Ponto da carne, Adicionais) e o combo (Bebida).
        assert_eq!(nomes(&completo, "grupos").len(), 3);
        let adicionais = completo["grupos"]
            .as_array()
            .expect("grupos")
            .iter()
            .find(|grupo| grupo["nome"] == "Adicionais")
            .expect("Adicionais");
        assert_eq!(nomes(adicionais, "opcoes"), ["Bacon", "Ovo", "Cebola"]);
        assert_eq!(completo["itens_do_combo"].as_array().expect("itens").len(), 2);
    }

    catalogo(&app, &vendedor, Some(atual)).await.assert_no_content();
    catalogo(&app, &vendedor, Some(atual + 5)).await.assert_no_content();

    app.get("/sync/catalogo").await.assert_redirect_to("/login");

    Ok(())
}

// CA3: o catálogo de uma loja nunca traz itens de outra.
#[laravel::test]
async fn catalogo_nao_traz_itens_de_outra_loja(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let gerente_centro = entrar(&app, "gerente@hamburgueriacentro.test").await;

    // O Centro nunca mexeu no catálogo: o aparelho sem catálogo recebe a versão 0, vazia, sem nada do Zé.
    let resposta = catalogo(&app, &gerente_centro, None).await;
    resposta.assert_ok();
    let vazio = resposta.json();
    assert_eq!(vazio["versao"], json!(0));
    for chave in ["categorias", "produtos", "grupos", "itens_do_combo"] {
        assert_eq!(vazio[chave], json!([]), "{chave} do Centro na versão 0");
    }
    catalogo(&app, &gerente_centro, Some(0)).await.assert_no_content();

    app.post("/categorias")
        .with_cookies_from(&gerente_centro)
        .json(&json!({ "nome": "Hambúrgueres" }))
        .await
        .assert_redirect();
    let resposta = catalogo(&app, &gerente_centro, None).await;
    resposta.assert_ok();
    let do_centro = resposta.json();
    assert_eq!(nomes(&do_centro, "categorias"), ["Hambúrgueres"]);
    for chave in ["produtos", "grupos", "itens_do_combo"] {
        assert_eq!(do_centro[chave], json!([]), "{chave} do Centro");
    }

    Ok(())
}

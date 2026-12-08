// H28: grupos de opções obrigatórias, adicionais pagos e grátis (RF-03, RN-05, D-31). O CA4
// (serviço de preço) e a validação têm teste de unidade em src/catalogo.rs.

mod comum;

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
    Ok(na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM lojas WHERE nome = {nome}")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("loja"))
}

async fn produto(loja: i64, nome: &str) -> laravel::Result<i64> {
    let nome = nome.to_string();
    Ok(em_loja(loja, async |tx| {
        db::query!(tx, "SELECT id FROM produtos WHERE nome = {nome}")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("produto"))
}

/// Grupos do produto como a página de edição recebe.
async fn grupos(app: &Application, sessao: &TestResponse, produto: i64) -> Vec<Value> {
    let pagina = app
        .get(&format!("/produtos/{produto}/editar"))
        .with_cookies_from(sessao)
        .await
        .assert_ok()
        .assert_inertia();
    pagina.component("Produtos/Edit");
    pagina
        .prop("grupos")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

async fn problemas(app: &Application, sessao: &TestResponse, produto: i64) -> Vec<Value> {
    let pagina = app
        .get(&format!("/produtos/{produto}/editar"))
        .with_cookies_from(sessao)
        .await
        .assert_inertia();
    pagina
        .prop("problemas")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

async fn disponivel(loja: i64, produto: i64) -> laravel::Result<bool> {
    Ok(em_loja(loja, async |tx| {
        db::query!(tx, "SELECT disponivel FROM produtos WHERE id = {produto}")
            .scalar::<bool>()
            .await
    })
    .await?
    .expect("produto"))
}

fn publicar(nome: &str, categoria: i64, preco: i64) -> Value {
    json!({ "categoria_id": categoria, "nome": nome, "preco_centavos": preco, "disponivel": true })
}

// CA1 e CA2: grupo com mínimo e máximo (mínimo > 0 é obrigatório) e opções pagas e grátis.
#[laravel::test]
async fn grupo_obrigatorio_e_opcional_com_opcoes_pagas_e_gratis(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let x_burger = produto(ze, "X-Burger").await?;
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;

    app.post(&format!("/produtos/{x_burger}/grupos"))
        .with_cookies_from(&gerente)
        .json(&json!({
            "nome": "Ponto da carne", "minimo": 1, "maximo": 1,
            "opcoes": [
                { "nome": "Mal passada", "preco_centavos": 0 },
                { "nome": "Ao ponto", "preco_centavos": 0 },
                { "nome": "Bem passada", "preco_centavos": 0 }
            ]
        }))
        .await
        .assert_redirect_to(&format!("/produtos/{x_burger}/editar"));
    app.post(&format!("/produtos/{x_burger}/grupos"))
        .with_cookies_from(&gerente)
        .json(&json!({
            "nome": "Extras", "minimo": 0, "maximo": 5,
            "opcoes": [
                { "nome": "Bacon", "preco_centavos": 400 },
                { "nome": "Cebola", "preco_centavos": 0 }
            ]
        }))
        .await
        .assert_redirect_to(&format!("/produtos/{x_burger}/editar"));

    let lista = grupos(&app, &gerente, x_burger).await;
    assert_eq!(lista.len(), 2);
    assert_eq!(lista[0]["nome"], "Ponto da carne");
    assert_eq!(
        (lista[0]["minimo"].as_i64(), lista[0]["maximo"].as_i64()),
        (Some(1), Some(1))
    );
    assert_eq!(lista[0]["opcoes"].as_array().map(Vec::len), Some(3));
    assert_eq!(lista[1]["nome"], "Extras");
    assert_eq!(lista[1]["minimo"], 0);
    assert_eq!(lista[1]["opcoes"][0]["preco_centavos"], 400);
    assert_eq!(lista[1]["opcoes"][1]["preco_centavos"], 0);
    // Grupos válidos não impedem o produto de seguir disponível.
    assert!(problemas(&app, &gerente, x_burger).await.is_empty());
    assert!(disponivel(ze, x_burger).await?);

    // Editar mantém o id das opções que ficam, cria as novas e apaga as que saíram.
    let extras = lista[1]["id"].as_i64().expect("id do grupo");
    let bacon = lista[1]["opcoes"][0]["id"].as_i64().expect("id do bacon");
    app.put(&format!("/grupos-de-opcoes/{extras}"))
        .with_cookies_from(&gerente)
        .json(&json!({
            "nome": "Extras", "minimo": 0, "maximo": 3,
            "opcoes": [
                { "id": bacon, "nome": "Bacon", "preco_centavos": 500 },
                { "nome": "Ovo", "preco_centavos": 300 }
            ]
        }))
        .await
        .assert_redirect_to(&format!("/produtos/{x_burger}/editar"));
    let lista = grupos(&app, &gerente, x_burger).await;
    let opcoes = lista[1]["opcoes"].as_array().expect("opções");
    assert_eq!(lista[1]["maximo"], 3);
    assert_eq!(opcoes.len(), 2);
    assert_eq!(opcoes[0]["id"].as_i64(), Some(bacon));
    assert_eq!(opcoes[0]["preco_centavos"], 500);
    assert_eq!(opcoes[1]["nome"], "Ovo");

    // Preço negativo, nome vazio e nome de grupo repetido são recusados.
    app.post(&format!("/produtos/{x_burger}/grupos"))
        .with_cookies_from(&gerente)
        .json(&json!({ "nome": "", "minimo": -1, "maximo": 0, "opcoes": [{ "nome": "", "preco_centavos": -5 }] }))
        .await
        .assert_invalid(&["nome", "minimo", "maximo", "opcoes.0.nome", "opcoes.0.preco_centavos"]);
    app.post(&format!("/produtos/{x_burger}/grupos"))
        .with_cookies_from(&gerente)
        .json(&json!({ "nome": "Extras", "minimo": 0, "maximo": 1, "opcoes": [] }))
        .await
        .assert_invalid(&["nome"]);

    app.delete(&format!("/grupos-de-opcoes/{extras}"))
        .with_cookies_from(&gerente)
        .await
        .assert_redirect_to(&format!("/produtos/{x_burger}/editar"));
    assert_eq!(grupos(&app, &gerente, x_burger).await.len(), 1);

    Ok(())
}

// CA3: mínimo maior que o máximo, ou menos opções que o mínimo, impede publicar o produto.
#[laravel::test]
async fn grupo_invalido_impede_publicar(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let sobremesas = em_loja(ze, async |tx| {
        db::query!(tx, "SELECT id FROM categorias WHERE nome = 'Sobremesas'")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("categoria");
    // Milkshake começa indisponível no seeder: pode guardar grupo incompleto como rascunho.
    let milkshake = produto(ze, "Milkshake").await?;
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;

    app.post(&format!("/produtos/{milkshake}/grupos"))
        .with_cookies_from(&dono)
        .json(&json!({ "nome": "Sabor", "minimo": 1, "maximo": 1, "opcoes": [] }))
        .await
        .assert_redirect_to(&format!("/produtos/{milkshake}/editar"));
    app.post(&format!("/produtos/{milkshake}/grupos"))
        .with_cookies_from(&dono)
        .json(&json!({
            "nome": "Coberturas", "minimo": 3, "maximo": 2,
            "opcoes": [{ "nome": "Chocolate", "preco_centavos": 0 }, { "nome": "Morango", "preco_centavos": 0 },
                       { "nome": "Caramelo", "preco_centavos": 0 }]
        }))
        .await
        .assert_redirect_to(&format!("/produtos/{milkshake}/editar"));
    assert_eq!(problemas(&app, &dono, milkshake).await.len(), 2);

    app.put(&format!("/produtos/{milkshake}"))
        .with_cookies_from(&dono)
        .json(&publicar("Milkshake", sobremesas, 1600))
        .await
        .assert_invalid(&["disponivel"]);
    assert!(!disponivel(ze, milkshake).await?);

    // Corrigido um dos grupos, ainda falta o outro.
    let lista = grupos(&app, &dono, milkshake).await;
    let sabor = lista[0]["id"].as_i64().expect("sabor");
    let coberturas = lista[1]["id"].as_i64().expect("coberturas");
    app.put(&format!("/grupos-de-opcoes/{sabor}"))
        .with_cookies_from(&dono)
        .json(&json!({
            "nome": "Sabor", "minimo": 1, "maximo": 1,
            "opcoes": [{ "nome": "Chocolate", "preco_centavos": 0 }, { "nome": "Morango", "preco_centavos": 0 }]
        }))
        .await
        .assert_redirect_to(&format!("/produtos/{milkshake}/editar"));
    app.put(&format!("/produtos/{milkshake}"))
        .with_cookies_from(&dono)
        .json(&publicar("Milkshake", sobremesas, 1600))
        .await
        .assert_invalid(&["disponivel"]);

    app.put(&format!("/grupos-de-opcoes/{coberturas}"))
        .with_cookies_from(&dono)
        .json(&json!({
            "nome": "Coberturas", "minimo": 0, "maximo": 2,
            "opcoes": [{ "nome": "Calda de chocolate", "preco_centavos": 200 }]
        }))
        .await
        .assert_redirect_to(&format!("/produtos/{milkshake}/editar"));
    assert!(problemas(&app, &dono, milkshake).await.is_empty());
    app.put(&format!("/produtos/{milkshake}"))
        .with_cookies_from(&dono)
        .json(&publicar("Milkshake", sobremesas, 1600))
        .await
        .assert_redirect_to(&format!("/produtos/{milkshake}/editar"));
    assert!(disponivel(ze, milkshake).await?);

    // Produto disponível não aceita grupo inválido (D-31), e nada é gravado.
    app.post(&format!("/produtos/{milkshake}/grupos"))
        .with_cookies_from(&dono)
        .json(&json!({ "nome": "Canudo", "minimo": 1, "maximo": 1, "opcoes": [] }))
        .await
        .assert_invalid(&["minimo"]);
    app.put(&format!("/grupos-de-opcoes/{sabor}"))
        .with_cookies_from(&dono)
        .json(&json!({ "nome": "Sabor", "minimo": 2, "maximo": 1, "opcoes": [{ "nome": "Chocolate", "preco_centavos": 0 }] }))
        .await
        .assert_invalid(&["minimo"]);
    let lista = grupos(&app, &dono, milkshake).await;
    assert_eq!(lista.len(), 2);
    assert_eq!(lista[0]["minimo"], 1);
    assert_eq!(lista[0]["opcoes"].as_array().map(Vec::len), Some(2));

    Ok(())
}

// Permissão e cruzamento: vendedor não mexe; grupo e produto de outra loja respondem 404.
#[laravel::test]
async fn so_quem_edita_produtos_e_so_na_propria_loja(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let x_burger = produto(ze, "X-Burger").await?;
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    app.post(&format!("/produtos/{x_burger}/grupos"))
        .with_cookies_from(&dono)
        .json(&json!({ "nome": "Molhos", "minimo": 0, "maximo": 2, "opcoes": [{ "nome": "Maionese", "preco_centavos": 0 }] }))
        .await
        .assert_redirect_to(&format!("/produtos/{x_burger}/editar"));
    let molhos = grupos(&app, &dono, x_burger).await[0]["id"].as_i64().expect("id");
    let grupo = json!({ "nome": "Trocado", "minimo": 0, "maximo": 1, "opcoes": [] });

    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    app.get(&format!("/produtos/{x_burger}/editar"))
        .with_cookies_from(&vendedor)
        .await
        .assert_forbidden();
    app.post(&format!("/produtos/{x_burger}/grupos"))
        .with_cookies_from(&vendedor)
        .json(&grupo)
        .await
        .assert_forbidden();
    app.put(&format!("/grupos-de-opcoes/{molhos}"))
        .with_cookies_from(&vendedor)
        .json(&grupo)
        .await
        .assert_forbidden();
    app.delete(&format!("/grupos-de-opcoes/{molhos}"))
        .with_cookies_from(&vendedor)
        .await
        .assert_forbidden();

    let gerente_centro = entrar(&app, "gerente@hamburgueriacentro.test").await;
    app.get(&format!("/produtos/{x_burger}/editar"))
        .with_cookies_from(&gerente_centro)
        .await
        .assert_not_found();
    app.post(&format!("/produtos/{x_burger}/grupos"))
        .with_cookies_from(&gerente_centro)
        .json(&grupo)
        .await
        .assert_not_found();
    app.put(&format!("/grupos-de-opcoes/{molhos}"))
        .with_cookies_from(&gerente_centro)
        .json(&grupo)
        .await
        .assert_not_found();
    app.delete(&format!("/grupos-de-opcoes/{molhos}"))
        .with_cookies_from(&gerente_centro)
        .await
        .assert_not_found();

    let lista = grupos(&app, &dono, x_burger).await;
    assert_eq!(lista.len(), 1);
    assert_eq!(lista[0]["nome"], "Molhos");

    Ok(())
}

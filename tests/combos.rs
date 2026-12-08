// H29: combos com itens fixos, escolhas e preço próprio (RF-04, D-32). A validação das escolhas
// (CA2) e o preço do conjunto (CA3) têm teste de unidade em src/catalogo.rs.

mod comum;

use app::catalogo::{self, EscolhaNoCombo, EscolhasDoGrupo};
use app::seeders::{COMBO_DO_ZE, SENHA_DEMONSTRACAO};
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

async fn id_de(loja: i64, tabela_nome: (&'static str, &str)) -> laravel::Result<i64> {
    let (tabela, nome) = tabela_nome;
    let nome = nome.to_string();
    let sql = match tabela {
        "produtos" => "SELECT id FROM produtos WHERE nome = $1",
        _ => "SELECT id FROM categorias WHERE nome = $1",
    };
    Ok(em_loja(loja, async |tx| tx.query(sql).bind(nome).scalar::<i64>().await)
        .await?
        .expect("id"))
}

async fn pagina(app: &Application, sessao: &TestResponse, produto: i64) -> (Vec<Value>, Vec<Value>, Vec<Value>, bool) {
    let pagina = app
        .get(&format!("/produtos/{produto}/editar"))
        .with_cookies_from(sessao)
        .await
        .assert_ok()
        .assert_inertia();
    let lista = |chave: &str| {
        pagina
            .prop(chave)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
    };
    let combo = pagina.prop("produto.combo").and_then(Value::as_bool).unwrap_or(false);
    (lista("itens"), lista("grupos"), lista("problemas"), combo)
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

// CA1: combo com itens fixos, escolha de produtos da loja e preço próprio.
#[laravel::test]
async fn combo_tem_itens_fixos_escolhas_e_preco_proprio(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let lanches = id_de(ze, ("categorias", "Lanches")).await?;
    let x_salada = id_de(ze, ("produtos", "X-Salada")).await?;
    let onion = id_de(ze, ("produtos", "Onion rings")).await?;
    let batata = id_de(ze, ("produtos", "Batata frita")).await?;
    let refri = id_de(ze, ("produtos", "Refrigerante lata")).await?;
    let suco = id_de(ze, ("produtos", "Suco natural")).await?;
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;

    // Combo nasce indisponível, mesmo pedido como disponível: sem itens ele não é vendido.
    app.post("/produtos")
        .with_cookies_from(&gerente)
        .json(
            &json!({ "categoria_id": lanches, "nome": "Combo Salada", "preco_centavos": 4200,
                       "disponivel": true, "combo": true }),
        )
        .await
        .assert_redirect_to(&format!(
            "/produtos/{}/editar",
            id_de(ze, ("produtos", "Combo Salada")).await?
        ));
    let combo = id_de(ze, ("produtos", "Combo Salada")).await?;
    assert!(!disponivel(ze, combo).await?);
    let (_, _, problemas, e_combo) = pagina(&app, &gerente, combo).await;
    assert!(e_combo);
    assert_eq!(problemas, [json!("O combo ainda não tem itens nem escolhas.")]);

    app.put(&format!("/produtos/{combo}/itens-do-combo"))
        .with_cookies_from(&gerente)
        .json(&json!({ "itens": [{ "produto_id": x_salada, "quantidade": 1 }] }))
        .await
        .assert_redirect_to(&format!("/produtos/{combo}/editar"));
    app.post(&format!("/produtos/{combo}/grupos"))
        .with_cookies_from(&gerente)
        .json(&json!({ "nome": "Acompanhamento", "minimo": 1, "maximo": 1, "opcoes": [
            { "nome": "x", "preco_centavos": 0, "produto_id": batata },
            { "nome": "x", "preco_centavos": 300, "produto_id": onion }
        ] }))
        .await
        .assert_redirect_to(&format!("/produtos/{combo}/editar"));
    app.post(&format!("/produtos/{combo}/grupos"))
        .with_cookies_from(&gerente)
        .json(&json!({ "nome": "Bebida", "minimo": 1, "maximo": 1, "opcoes": [
            { "nome": "x", "preco_centavos": 0, "produto_id": refri },
            { "nome": "x", "preco_centavos": 200, "produto_id": suco }
        ] }))
        .await
        .assert_redirect_to(&format!("/produtos/{combo}/editar"));

    let (itens, grupos, problemas, _) = pagina(&app, &gerente, combo).await;
    assert!(problemas.is_empty());
    assert_eq!(itens.len(), 1);
    assert_eq!(itens[0]["nome"], "X-Salada");
    assert_eq!(itens[0]["quantidade"], 1);
    // A opção do combo leva o nome do produto escolhido, não o que veio no formulário.
    assert_eq!(grupos[0]["opcoes"][1]["nome"], "Onion rings");
    assert_eq!(grupos[0]["opcoes"][1]["produto_id"].as_i64(), Some(onion));
    assert_eq!(grupos[0]["opcoes"][1]["preco_centavos"], 300);
    assert_eq!(grupos[1]["opcoes"][0]["nome"], "Refrigerante lata");

    app.put(&format!("/produtos/{combo}"))
        .with_cookies_from(&gerente)
        .json(&json!({ "categoria_id": lanches, "nome": "Combo Salada", "preco_centavos": 4200, "disponivel": true }))
        .await
        .assert_redirect_to(&format!("/produtos/{combo}/editar"));
    assert!(disponivel(ze, combo).await?);

    // O combo de exemplo do seeder segue o mesmo formato.
    let exemplo = id_de(ze, ("produtos", COMBO_DO_ZE.0)).await?;
    let (itens, grupos, problemas, e_combo) = pagina(&app, &gerente, exemplo).await;
    assert!(e_combo && problemas.is_empty());
    assert_eq!(itens.len(), COMBO_DO_ZE.3.len());
    assert_eq!(grupos[0]["nome"], (COMBO_DO_ZE.4).0);
    assert!(disponivel(ze, exemplo).await?);

    Ok(())
}

// CA1: só entram produtos comuns da própria loja; combo disponível não fica vazio.
#[laravel::test]
async fn combo_so_aceita_produtos_comuns_da_loja(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let centro = loja("Hamburgueria Centro").await?;
    let exemplo = id_de(ze, ("produtos", COMBO_DO_ZE.0)).await?;
    let x_burger = id_de(ze, ("produtos", "X-Burger")).await?;
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    let (itens_antes, grupos_antes, _, _) = pagina(&app, &dono, exemplo).await;

    // Produto de outra loja.
    let gerente_centro = entrar(&app, "gerente@hamburgueriacentro.test").await;
    app.post("/categorias")
        .with_cookies_from(&gerente_centro)
        .json(&json!({ "nome": "Burgers" }))
        .await
        .assert_redirect_to("/categorias");
    let burgers = id_de(centro, ("categorias", "Burgers")).await?;
    app.post("/produtos")
        .with_cookies_from(&gerente_centro)
        .json(&json!({ "categoria_id": burgers, "nome": "Smash", "preco_centavos": 2900, "disponivel": true }))
        .await
        .assert_redirect_to("/produtos");
    let smash = id_de(centro, ("produtos", "Smash")).await?;

    app.put(&format!("/produtos/{exemplo}/itens-do-combo"))
        .with_cookies_from(&dono)
        .json(&json!({ "itens": [{ "produto_id": smash, "quantidade": 1 }] }))
        .await
        .assert_invalid(&["itens"]);
    app.put(&format!("/produtos/{exemplo}/itens-do-combo"))
        .with_cookies_from(&dono)
        .json(&json!({ "itens": [{ "produto_id": exemplo, "quantidade": 1 }] }))
        .await
        .assert_invalid(&["itens"]);
    app.put(&format!("/produtos/{exemplo}/itens-do-combo"))
        .with_cookies_from(&dono)
        .json(&json!({ "itens": [{ "produto_id": x_burger, "quantidade": 0 }] }))
        .await
        .assert_invalid(&["itens.0.quantidade"]);
    app.post(&format!("/produtos/{exemplo}/grupos"))
        .with_cookies_from(&dono)
        .json(&json!({ "nome": "Sobremesa", "minimo": 0, "maximo": 1, "opcoes": [
            { "nome": "Smash", "preco_centavos": 0, "produto_id": smash }
        ] }))
        .await
        .assert_invalid(&["opcoes"]);
    app.post(&format!("/produtos/{exemplo}/grupos"))
        .with_cookies_from(&dono)
        .json(&json!({ "nome": "Sobremesa", "minimo": 0, "maximo": 1, "opcoes": [
            { "nome": "Sem produto", "preco_centavos": 0 }
        ] }))
        .await
        .assert_invalid(&["opcoes"]);
    // Itens fixos de produto que não é combo também são recusados.
    app.put(&format!("/produtos/{x_burger}/itens-do-combo"))
        .with_cookies_from(&dono)
        .json(&json!({ "itens": [] }))
        .await
        .assert_invalid(&["itens"]);

    // Combo disponível sem itens fixos e com a escolha excluída ficaria vazio: recusado.
    app.put(&format!("/produtos/{exemplo}/itens-do-combo"))
        .with_cookies_from(&dono)
        .json(&json!({ "itens": [] }))
        .await
        .assert_redirect_to(&format!("/produtos/{exemplo}/editar"));
    let bebida = grupos_antes[0]["id"].as_i64().expect("grupo");
    app.delete(&format!("/grupos-de-opcoes/{bebida}"))
        .with_cookies_from(&dono)
        .await
        .assert_invalid(&["grupo"]);

    let (itens, grupos, _, _) = pagina(&app, &dono, exemplo).await;
    assert!(itens.is_empty());
    assert_eq!(grupos, grupos_antes);
    assert_eq!(itens_antes.len(), COMBO_DO_ZE.3.len());

    // Vendedor não monta combo.
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    app.put(&format!("/produtos/{exemplo}/itens-do-combo"))
        .with_cookies_from(&vendedor)
        .json(&json!({ "itens": [{ "produto_id": x_burger, "quantidade": 1 }] }))
        .await
        .assert_forbidden();

    Ok(())
}

// CA2 e CA3 pelo serviço, com os números do combo de exemplo: escolha obrigatória confere e o
// preço do combo vale para o conjunto.
#[test]
fn combo_de_exemplo_confere_escolha_e_preco() {
    let (_, _, preco, _, (bebida, opcoes)) = COMBO_DO_ZE;
    let grupo = |marcadas| EscolhasDoGrupo {
        nome: bebida.to_string(),
        minimo: 1,
        maximo: 1,
        marcadas,
    };
    assert!(catalogo::conferir_escolhas(&[grupo(0)]).is_err());
    assert!(catalogo::conferir_escolhas(&[grupo(1)]).is_ok());

    let suco = EscolhaNoCombo {
        acrescimo: opcoes[1].1,
        adicionais: vec![],
    };
    assert_eq!(catalogo::preco_do_combo(preco, &[suco], &[400]), 3900 + 200 + 400);
}

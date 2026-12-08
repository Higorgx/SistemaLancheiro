// H33: confirmar venda (RF-02, RF-23 CA3). O aparelho manda `venda_criada`; o servidor confere pelo
// catálogo da versão que o aparelho usou e grava a venda com preço congelado. A conferência em si
// tem teste de unidade em src/vendas.rs.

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

/// O catálogo que o aparelho baixa (e que o servidor guarda por versão).
async fn baixar(app: &Application, sessao: &TestResponse) -> Value {
    let resposta = app.get("/sync/catalogo").with_cookies_from(sessao).await;
    resposta.assert_ok();
    resposta.json()
}

fn produto(catalogo: &Value, nome: &str) -> i64 {
    catalogo["produtos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|produto| produto["nome"] == nome)
        .and_then(|produto| produto["id"].as_i64())
        .unwrap_or_else(|| panic!("produto {nome}"))
}

fn opcao(catalogo: &Value, nome: &str) -> i64 {
    catalogo["grupos"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|grupo| grupo["opcoes"].as_array().unwrap())
        .find(|opcao| opcao["nome"] == nome)
        .and_then(|opcao| opcao["id"].as_i64())
        .unwrap_or_else(|| panic!("opção {nome}"))
}

fn evento(id: &str, loja: i64, sequencia: i64, dados: Value) -> Value {
    json!({
        "id": id,
        "loja": loja,
        "tipo": "venda_criada",
        "aparelho": "A1B2",
        "sequencia": sequencia,
        "criado_em": "2026-12-08T12:00:00-03:00",
        "dados": dados,
    })
}

async fn enviar(app: &Application, sessao: &TestResponse, eventos: Vec<Value>) -> Vec<Value> {
    let resposta = app
        .post("/sync/eventos")
        .with_cookies_from(sessao)
        .json(&json!({ "eventos": eventos }))
        .await;
    resposta.assert_ok();
    resposta.json().as_array().unwrap().clone()
}

async fn vendas(loja: i64) -> laravel::Result<Vec<(String, i64)>> {
    em_loja(loja, async |tx| {
        let linhas = db::query!(tx, "SELECT numero, total_centavos FROM vendas ORDER BY id")
            .select()
            .await?;
        linhas
            .iter()
            .map(|linha| {
                Ok((
                    linha.try_get::<String>("numero")?,
                    linha.try_get::<i64>("total_centavos")?,
                ))
            })
            .collect()
    })
    .await
}

const UM: &str = "0195f4a0-0000-7000-8000-0000000000a1";
const DOIS: &str = "0195f4a0-0000-7000-8000-0000000000a2";
const TRES: &str = "0195f4a0-0000-7000-8000-0000000000a3";

// CA3: venda aceita fica gravada com itens, opções, observações e preço congelado; reenvio não duplica.
#[laravel::test]
async fn venda_aceita_e_gravada_com_preco_congelado_e_reenvio_nao_duplica(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let catalogo = baixar(&app, &vendedor).await;
    let versao = catalogo["versao"].as_i64().unwrap();
    let (x_salada, refri, combo) = (
        produto(&catalogo, "X-Salada"),
        produto(&catalogo, "Refrigerante lata"),
        produto(&catalogo, "Combo X-Burger"),
    );

    let venda = evento(
        UM,
        ze,
        1,
        json!({
            "numero": "A1B2-0001",
            "catalogo_versao": versao,
            "total_centavos": 2 * 3200 + 700 + 4100,
            "itens": [
                { "produto_id": x_salada, "quantidade": 2, "preco_centavos": 3200, "observacao": "sem tomate",
                  "opcoes": [opcao(&catalogo, "Ao ponto"), opcao(&catalogo, "Bacon"), opcao(&catalogo, "Cebola")] },
                { "produto_id": refri, "quantidade": 1, "preco_centavos": 700, "observacao": "" },
                { "produto_id": combo, "quantidade": 1, "preco_centavos": 4100,
                  "opcoes": [opcao(&catalogo, "Suco natural")] },
            ],
        }),
    );
    let resultado = enviar(&app, &vendedor, vec![venda.clone()]).await;
    assert_eq!(resultado[0]["estado"], "confirmado", "{resultado:?}");
    assert_eq!(vendas(ze).await?, [("A1B2-0001".to_string(), 11200)]);

    let itens = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "SELECT i.nome, i.quantidade, i.preco_centavos, i.observacao, i.opcoes, i.inclui
             FROM itens_da_venda i JOIN vendas v ON v.id = i.venda_id ORDER BY i.ordem"
        )
        .select()
        .await
    })
    .await?;
    assert_eq!(itens.len(), 3);
    assert_eq!(itens[0].try_get::<String>("nome")?, "X-Salada");
    assert_eq!(itens[0].try_get::<i32>("quantidade")?, 2);
    assert_eq!(itens[0].try_get::<i64>("preco_centavos")?, 3200);
    assert_eq!(
        itens[0].try_get::<Option<String>>("observacao")?.as_deref(),
        Some("sem tomate")
    );
    let opcoes = itens[0].try_get::<Value>("opcoes")?;
    let nomes: Vec<&str> = opcoes
        .as_array()
        .unwrap()
        .iter()
        .map(|o| o["nome"].as_str().unwrap())
        .collect();
    assert_eq!(nomes, ["Ao ponto", "Bacon", "Cebola"]);
    assert_eq!(opcoes[1]["preco_centavos"], 400);
    assert_eq!(itens[1].try_get::<Option<String>>("observacao")?, None);
    assert_eq!(
        itens[2].try_get::<Value>("inclui")?,
        json!(["1 X-Burger", "1 Batata frita"])
    );
    assert_eq!(itens[2].try_get::<Value>("opcoes")?[0]["nome"], "Suco natural");

    // Reenvio do mesmo evento devolve o mesmo resultado e não grava outra venda.
    let reenvio = enviar(&app, &vendedor, vec![venda]).await;
    assert_eq!(reenvio, resultado);
    assert_eq!(vendas(ze).await?.len(), 1);

    // Preço congelado: mudar o catálogo depois não muda a venda.
    em_loja(ze, async |tx| {
        db::query!(tx, "UPDATE produtos SET preco_centavos = 9900 WHERE id = {x_salada}")
            .update()
            .await
    })
    .await?;
    let preco = em_loja(ze, async |tx| {
        db::query!(tx, "SELECT preco_centavos FROM itens_da_venda WHERE nome = 'X-Salada'")
            .scalar::<i64>()
            .await
    })
    .await?;
    assert_eq!(preco, Some(3200));

    Ok(())
}

// CA2: o servidor confere obrigatórias e preços pelo catálogo da versão informada; venda inválida fica
// `rejeitada` com motivo e nada é gravado.
#[laravel::test]
async fn venda_invalida_fica_rejeitada_e_a_conferencia_usa_a_versao_informada(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let antigo = baixar(&app, &vendedor).await;
    let versao_antiga = antigo["versao"].as_i64().unwrap();
    let x_salada = produto(&antigo, "X-Salada");
    let ao_ponto = opcao(&antigo, "Ao ponto");

    let salada = |versao: i64, preco: i64, opcoes: Vec<i64>| {
        json!({
            "numero": "A1B2-0002",
            "catalogo_versao": versao,
            "total_centavos": preco,
            "itens": [{ "produto_id": x_salada, "quantidade": 1, "preco_centavos": preco, "opcoes": opcoes }],
        })
    };

    // Opção obrigatória faltando, preço que não confere, versão que nunca foi entregue e dados quebrados.
    let recusas = enviar(
        &app,
        &vendedor,
        vec![
            evento(UM, ze, 1, salada(versao_antiga, 2800, vec![])),
            evento(DOIS, ze, 2, salada(versao_antiga, 100, vec![ao_ponto])),
            evento(TRES, ze, 3, salada(versao_antiga + 1000, 2800, vec![ao_ponto])),
            evento(
                "0195f4a0-0000-7000-8000-0000000000a4",
                ze,
                4,
                json!({ "itens": "nada" }),
            ),
        ],
    )
    .await;
    let motivos: Vec<&str> = recusas
        .iter()
        .map(|resultado| {
            assert_eq!(resultado["estado"], "rejeitado", "{resultado}");
            resultado["motivo"].as_str().unwrap()
        })
        .collect();
    assert!(
        motivos[0].starts_with("X-Salada:") && motivos[0].contains("Ponto da carne"),
        "{}",
        motivos[0]
    );
    assert!(motivos[1].contains("R$ 28,00"), "{}", motivos[1]);
    assert!(motivos[2].contains("não foi entregue"), "{}", motivos[2]);
    assert!(motivos[3].starts_with("Dados da venda inválidos"), "{}", motivos[3]);
    assert!(vendas(ze).await?.is_empty());

    // Combo (H29 CA2 e CA3, C-009): sem a escolha obrigatória não confirma, e o preço vale para o
    // conjunto: cobrar os itens avulsos (X-Burger 25,00 + Batata 22,00 + Suco 9,00) não confere.
    let combo = produto(&antigo, "Combo X-Burger");
    let suco = opcao(&antigo, "Suco natural");
    let do_combo = |preco: i64, opcoes: Vec<i64>| {
        json!({
            "numero": "A1B2-0003",
            "catalogo_versao": versao_antiga,
            "total_centavos": preco,
            "itens": [{ "produto_id": combo, "quantidade": 1, "preco_centavos": preco, "opcoes": opcoes }],
        })
    };
    let combos = enviar(
        &app,
        &vendedor,
        vec![
            evento("0195f4a0-0000-7000-8000-0000000000a5", ze, 7, do_combo(3900, vec![])),
            evento(
                "0195f4a0-0000-7000-8000-0000000000a6",
                ze,
                8,
                do_combo(5600, vec![suco]),
            ),
        ],
    )
    .await;
    assert_eq!(combos[0]["estado"], "rejeitado");
    assert!(
        combos[0]["motivo"].as_str().unwrap().starts_with("Combo X-Burger:"),
        "{}",
        combos[0]
    );
    assert!(
        combos[0]["motivo"].as_str().unwrap().contains("Bebida"),
        "{}",
        combos[0]
    );
    assert_eq!(combos[1]["estado"], "rejeitado");
    assert!(
        combos[1]["motivo"].as_str().unwrap().contains("R$ 41,00"),
        "{}",
        combos[1]
    );
    assert!(vendas(ze).await?.is_empty());

    // O preço muda e o aparelho baixa a versão nova. A venda feita com a versão antiga confere pela antiga;
    // na versão nova, o preço antigo não confere mais.
    em_loja(ze, async |tx| {
        db::query!(tx, "UPDATE produtos SET preco_centavos = 3000 WHERE id = {x_salada}")
            .update()
            .await
    })
    .await?;
    let novo = baixar(&app, &vendedor).await;
    let versao_nova = novo["versao"].as_i64().unwrap();
    assert!(versao_nova > versao_antiga);

    let resultado = enviar(
        &app,
        &vendedor,
        vec![
            evento(
                "0195f4a0-0000-7000-8000-0000000000b1",
                ze,
                5,
                salada(versao_antiga, 2800, vec![ao_ponto]),
            ),
            evento(
                "0195f4a0-0000-7000-8000-0000000000b2",
                ze,
                6,
                salada(versao_nova, 2800, vec![ao_ponto]),
            ),
        ],
    )
    .await;
    assert_eq!(resultado[0]["estado"], "confirmado", "{}", resultado[0]);
    assert_eq!(resultado[1]["estado"], "rejeitado", "{}", resultado[1]);
    assert!(resultado[1]["motivo"].as_str().unwrap().contains("R$ 30,00"));
    assert_eq!(vendas(ze).await?, [("A1B2-0002".to_string(), 2800)]);

    Ok(())
}

// H29 CA3 (C-009): adicionais pagos dentro do combo somam ao preço do conjunto. O adicional é um grupo
// do próprio combo (D-32), como a escolha da bebida.
#[laravel::test]
async fn adicional_pago_dentro_do_combo_soma_ao_preco_do_conjunto(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    em_loja(ze, async |tx| {
        let grupo = db::query!(
            tx,
            "INSERT INTO grupos_de_opcoes (tenant_id, produto_id, nome, minimo, maximo, created_at, updated_at)
             SELECT {ze}, id, 'Adicionais do lanche', 0, 2, now(), now() FROM produtos WHERE nome = 'Combo X-Burger'
             RETURNING id"
        )
        .scalar::<i64>()
        .await?;
        db::query!(
            tx,
            "INSERT INTO opcoes (tenant_id, grupo_id, nome, preco_centavos, ordem, created_at, updated_at)
             VALUES ({ze}, {grupo}, 'Bacon no lanche', 400, 0, now(), now())"
        )
        .insert()
        .await
    })
    .await?;
    let catalogo = baixar(&app, &vendedor).await;
    let versao = catalogo["versao"].as_i64().unwrap();
    let combo = produto(&catalogo, "Combo X-Burger");
    let opcoes = vec![opcao(&catalogo, "Suco natural"), opcao(&catalogo, "Bacon no lanche")];
    let venda = |numero: &str, preco: i64| {
        json!({
            "numero": numero,
            "catalogo_versao": versao,
            "total_centavos": preco,
            "itens": [{ "produto_id": combo, "quantidade": 1, "preco_centavos": preco, "opcoes": opcoes }],
        })
    };

    let resultado = enviar(
        &app,
        &vendedor,
        vec![
            // Sem o adicional no preço: 39,00 + 2,00 do suco não confere.
            evento("0195f4a0-0000-7000-8000-0000000000d1", ze, 1, venda("A1B2-0001", 4100)),
            // 39,00 do combo + 2,00 do suco + 4,00 do bacon.
            evento("0195f4a0-0000-7000-8000-0000000000d2", ze, 2, venda("A1B2-0002", 4500)),
        ],
    )
    .await;
    assert_eq!(resultado[0]["estado"], "rejeitado", "{}", resultado[0]);
    assert!(
        resultado[0]["motivo"].as_str().unwrap().contains("R$ 45,00"),
        "{}",
        resultado[0]
    );
    assert_eq!(resultado[1]["estado"], "confirmado", "{}", resultado[1]);
    assert_eq!(vendas(ze).await?, [("A1B2-0002".to_string(), 4500)]);

    Ok(())
}

// Cruzamento: a cópia do catálogo de outra loja não serve para conferir venda nesta.
#[laravel::test]
async fn venda_nao_usa_catalogo_de_outra_loja(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let centro = loja("Hamburgueria Centro").await?;
    let vendedor_ze = entrar(&app, "vendedor@lancheriadoze.test").await;
    let do_ze = baixar(&app, &vendedor_ze).await;
    let versao = do_ze["versao"].as_i64().unwrap();
    let refri = produto(&do_ze, "Refrigerante lata");

    let gerente_centro = entrar(&app, "gerente@hamburgueriacentro.test").await;
    let resultado = enviar(
        &app,
        &gerente_centro,
        vec![evento(
            UM,
            centro,
            1,
            json!({
                "numero": "C-0001",
                "catalogo_versao": versao,
                "total_centavos": 700,
                "itens": [{ "produto_id": refri, "quantidade": 1, "preco_centavos": 700 }],
            }),
        )],
    )
    .await;
    assert_eq!(resultado[0]["estado"], "rejeitado", "{}", resultado[0]);
    assert!(vendas(centro).await?.is_empty());
    assert!(vendas(ze).await?.is_empty());

    Ok(())
}

// H34: comanda na cozinha em tempo real (RF-02 CA3, RF-04 CA2, RNF-14). A tela em si tem teste de
// navegador em e2e/pdv.spec.ts; o texto da comanda tem teste de unidade em src/vendas.rs.

use app::events::PedidoConfirmado;
use app::seeders::SENHA_DEMONSTRACAO;
use app::tenant::{em_loja, na_plataforma};
use laravel::broadcast;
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

fn id_de(catalogo: &Value, lista: &str, nome: &str) -> i64 {
    let itens: Vec<&Value> = match lista {
        "opcoes" => catalogo["grupos"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|grupo| grupo["opcoes"].as_array().unwrap())
            .collect(),
        _ => catalogo[lista].as_array().unwrap().iter().collect(),
    };
    itens
        .into_iter()
        .find(|item| item["nome"] == nome)
        .and_then(|item| item["id"].as_i64())
        .unwrap_or_else(|| panic!("{nome}"))
}

/// Baixa o catálogo e confirma uma venda como o PDV faria. Devolve o estado do evento.
async fn vender(
    app: &Application,
    sessao: &TestResponse,
    loja: i64,
    id: &str,
    numero: &str,
    criada_em: &str,
    pagar_errado: bool,
) -> String {
    let resposta = app.get("/sync/catalogo").with_cookies_from(sessao).await;
    resposta.assert_ok();
    let catalogo = resposta.json();
    let preco = if pagar_errado { 1 } else { 3200 };
    let evento = json!({
        "id": id,
        "loja": loja,
        "tipo": "venda_criada",
        "aparelho": "A1B2",
        "sequencia": 1,
        "criado_em": criada_em,
        "dados": {
            "numero": numero,
            "catalogo_versao": catalogo["versao"],
            "total_centavos": 2 * preco,
            "itens": [{
                "produto_id": id_de(&catalogo, "produtos", "X-Salada"),
                "quantidade": 2,
                "preco_centavos": preco,
                "observacao": "sem tomate",
                "opcoes": [id_de(&catalogo, "opcoes", "Ao ponto"), id_de(&catalogo, "opcoes", "Bacon")],
            }],
        },
    });
    let resposta = app
        .post("/sync/eventos")
        .with_cookies_from(sessao)
        .json(&json!({ "eventos": [evento] }))
        .await;
    resposta.assert_ok();
    resposta.json()[0]["estado"].as_str().unwrap().to_string()
}

async fn comandas(loja: i64) -> laravel::Result<Vec<String>> {
    em_loja(loja, async |tx| {
        let linhas = db::query!(
            tx,
            "SELECT conteudo FROM documentos_impressao WHERE tipo = 'comanda_cozinha' ORDER BY created_at"
        )
        .select()
        .await?;
        linhas.iter().map(|linha| linha.try_get::<String>("conteudo")).collect()
    })
    .await
}

const UM: &str = "0195f4a0-0000-7000-8000-0000000000c1";
const DOIS: &str = "0195f4a0-0000-7000-8000-0000000000c2";
const TRES: &str = "0195f4a0-0000-7000-8000-0000000000c3";

// CA1: venda aceita gera a comanda na fila de impressão e o aviso no canal da cozinha da loja.
// Venda rejeitada e reenvio não geram nada.
#[laravel::test]
async fn venda_aceita_gera_comanda_e_aviso_no_canal_da_loja(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let transmissoes = broadcast::fake();
    let ze = loja("Lancheria do Zé").await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;

    let estado = vender(&app, &vendedor, ze, UM, "A1B2-0001", "2026-12-08T12:00:00-03:00", false).await;
    assert_eq!(estado, "confirmado");
    let feitas = comandas(ze).await?;
    assert_eq!(feitas.len(), 1);
    assert_eq!(
        feitas[0],
        "COZINHA - Pedido A1B2-0001\n2x X-Salada\n   Ao ponto\n   + Bacon\n   Obs.: sem tomate"
    );
    transmissoes.assert_broadcasted_times::<PedidoConfirmado>(1);
    transmissoes.assert_broadcasted_where::<PedidoConfirmado>(|evento| {
        evento.channels == [format!("private-loja.{ze}.cozinha")]
            && evento.payload["numero"] == "A1B2-0001"
            && evento.payload["pedido_id"] == UM
    });

    // Reenvio do mesmo evento e venda rejeitada não fazem comanda nem aviso.
    vender(&app, &vendedor, ze, UM, "A1B2-0001", "2026-12-08T12:00:00-03:00", false).await;
    let rejeitada = vender(
        &app,
        &vendedor,
        ze,
        DOIS,
        "A1B2-0002",
        "2026-12-08T12:01:00-03:00",
        true,
    )
    .await;
    assert_eq!(rejeitada, "rejeitado");
    assert_eq!(comandas(ze).await?.len(), 1);
    transmissoes.assert_broadcasted_times::<PedidoConfirmado>(1);

    Ok(())
}

// CA2 (lado do servidor): a fila vem do mais antigo para o mais novo, com itens, opções e
// observações; "Pronto" tira o pedido da fila.
#[laravel::test]
async fn fila_da_cozinha_do_mais_antigo_e_pronto_tira_da_fila(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    // O detalhe do item mostra o que vai no lanche, como está no cadastro do produto.
    em_loja(ze, async |tx| {
        db::query!(
            tx,
            "UPDATE produtos SET ingredientes = 'Pão, carne, queijo, salada' WHERE nome = 'X-Salada'"
        )
        .update()
        .await
    })
    .await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    vender(
        &app,
        &vendedor,
        ze,
        DOIS,
        "A1B2-0002",
        "2026-12-08T12:05:00-03:00",
        false,
    )
    .await;
    vender(&app, &vendedor, ze, UM, "A1B2-0001", "2026-12-08T12:00:00-03:00", false).await;

    let pagina = app
        .get("/cozinha")
        .with_cookies_from(&vendedor)
        .await
        .assert_ok()
        .assert_inertia();
    let pagina = pagina
        .component("Cozinha/Index")
        .has_count("pedidos", 2)
        .equals("pedidos.0.numero", "A1B2-0001")
        .equals("pedidos.1.numero", "A1B2-0002")
        // H109 CA3: a comanda diz como o pedido sai.
        .equals("pedidos.0.saida", "balcao")
        .equals("pedidos.0.itens.0.nome", "X-Salada")
        .equals("pedidos.0.itens.0.quantidade", 2)
        .equals("pedidos.0.itens.0.observacao", "sem tomate")
        .equals("pedidos.0.itens.0.opcoes.1.nome", "Bacon")
        .equals("pedidos.0.itens.0.ingredientes", "Pão, carne, queijo, salada");
    let primeiro = pagina.prop("pedidos.0.id").and_then(Value::as_i64).unwrap();

    app.put(&format!("/cozinha/{primeiro}/pronto"))
        .with_cookies_from(&vendedor)
        .await
        .assert_redirect_to("/cozinha");
    app.get("/cozinha")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .has_count("pedidos", 1)
        .equals("pedidos.0.numero", "A1B2-0002");
    // Pronto duas vezes: o pedido já saiu da fila.
    app.put(&format!("/cozinha/{primeiro}/pronto"))
        .with_cookies_from(&vendedor)
        .await
        .assert_not_found();

    // H140: o pronto fica em "Acabaram de sair" e volta para a fila na ordem de chegada.
    app.get("/cozinha")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .has_count("recentes", 1)
        .equals("recentes.0.numero", "A1B2-0001");
    app.delete(&format!("/cozinha/{primeiro}/pronto"))
        .with_cookies_from(&vendedor)
        .await
        .assert_redirect_to("/cozinha");
    app.get("/cozinha")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .has_count("pedidos", 2)
        .equals("pedidos.0.numero", "A1B2-0001")
        .has_count("recentes", 0);
    // Depois de 5 minutos, o pronto não volta mais.
    app.put(&format!("/cozinha/{primeiro}/pronto"))
        .with_cookies_from(&vendedor)
        .await
        .assert_redirect_to("/cozinha");
    em_loja(ze, async |tx| {
        db::query!(
            tx,
            "UPDATE vendas SET pronta_em = now() - interval '6 minutes' WHERE id = {primeiro}"
        )
        .update()
        .await
    })
    .await?;
    app.delete(&format!("/cozinha/{primeiro}/pronto"))
        .with_cookies_from(&vendedor)
        .await
        .assert_not_found();

    Ok(())
}

// C-012 (D-58): venda cancelada depois de ir para a cozinha continua na fila com a situação, para a
// cozinha não preparar; "Pronto" a tira da fila como qualquer pedido.
#[laravel::test]
async fn venda_cancelada_fica_na_fila_marcada_ate_a_cozinha_tirar(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    vender(&app, &vendedor, ze, UM, "A1B2-0001", "2026-12-08T12:00:00-03:00", false).await;
    let pagina = app.get("/cozinha").with_cookies_from(&vendedor).await.assert_inertia();
    let pagina = pagina.equals("pedidos.0.situacao", "pendente");
    let venda = pagina.prop("pedidos.0.id").and_then(Value::as_i64).unwrap();

    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    app.post(&format!("/vendas/{venda}/correcoes"))
        .with_cookies_from(&gerente)
        .header("referer", format!("/vendas/{venda}"))
        .json(&json!({ "acao": "cancelamento", "motivo": "Cliente desistiu" }))
        .await
        .assert_redirect_to(&format!("/vendas/{venda}"));

    app.get("/cozinha")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .has_count("pedidos", 1)
        .equals("pedidos.0.numero", "A1B2-0001")
        .equals("pedidos.0.situacao", "cancelada");
    app.put(&format!("/cozinha/{venda}/pronto"))
        .with_cookies_from(&vendedor)
        .await
        .assert_redirect_to("/cozinha");
    app.get("/cozinha")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .has_count("pedidos", 0);
    Ok(())
}

// CA3: usuário de outra loja não vê a cozinha desta loja nem marca pedido dela como pronto.
#[laravel::test]
async fn outra_loja_nao_ve_nem_mexe_na_cozinha(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    vender(
        &app,
        &vendedor,
        ze,
        TRES,
        "A1B2-0003",
        "2026-12-08T12:00:00-03:00",
        false,
    )
    .await;
    let pedido = app
        .get("/cozinha")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .prop("pedidos.0.id")
        .and_then(Value::as_i64)
        .unwrap();

    let gerente_centro = entrar(&app, "gerente@hamburgueriacentro.test").await;
    app.get("/cozinha")
        .with_cookies_from(&gerente_centro)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("pedidos", 0);
    app.put(&format!("/cozinha/{pedido}/pronto"))
        .with_cookies_from(&gerente_centro)
        .await
        .assert_not_found();
    app.get("/cozinha")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .has_count("pedidos", 1);

    // Contador não vende: não abre a cozinha.
    let contador = entrar(&app, "contador@lancheiro.test").await;
    let contador = app
        .post("/lojas/ativa")
        .with_cookies_from(&contador)
        .form([("loja_id", ze.to_string())])
        .await;
    app.get("/cozinha")
        .with_cookies_from(&contador)
        .await
        .assert_forbidden();

    Ok(())
}

// H141: o painel de senha mostra o que está sendo preparado e o pronto por 15 minutos, sem
// pedido cancelado.
#[laravel::test]
async fn painel_de_senha_mostra_preparando_e_pronto(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    vender(&app, &vendedor, ze, UM, "A1B2-0001", "2026-12-08T12:00:00-03:00", false).await;
    vender(
        &app,
        &vendedor,
        ze,
        DOIS,
        "A1B2-0002",
        "2026-12-08T12:05:00-03:00",
        false,
    )
    .await;
    vender(
        &app,
        &vendedor,
        ze,
        TRES,
        "A1B2-0003",
        "2026-12-08T12:06:00-03:00",
        false,
    )
    .await;
    em_loja(ze, async |tx| {
        db::query!(
            tx,
            "UPDATE vendas SET situacao = 'cancelada' WHERE numero = 'A1B2-0003'"
        )
        .update()
        .await
    })
    .await?;
    let primeiro = app
        .get("/cozinha")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .prop("pedidos.0.id")
        .and_then(Value::as_i64)
        .unwrap();
    app.put(&format!("/cozinha/{primeiro}/pronto"))
        .with_cookies_from(&vendedor)
        .await
        .assert_redirect_to("/cozinha");

    app.get("/senhas")
        .with_cookies_from(&vendedor)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Senhas/Index")
        .has_count("preparando", 1)
        .equals("preparando.0.numero", "A1B2-0002")
        .has_count("prontos", 1)
        .equals("prontos.0.numero", "A1B2-0001");

    // Depois de 15 minutos, o pronto sai da tela.
    em_loja(ze, async |tx| {
        db::query!(
            tx,
            "UPDATE vendas SET pronta_em = now() - interval '16 minutes' WHERE id = {primeiro}"
        )
        .update()
        .await
    })
    .await?;
    app.get("/senhas")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .has_count("prontos", 0);
    Ok(())
}

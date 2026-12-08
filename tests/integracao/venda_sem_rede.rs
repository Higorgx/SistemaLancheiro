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

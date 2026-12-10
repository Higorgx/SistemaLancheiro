// Tendências para o dono (pedido do usuário, 2026-12-09) sobre as vendas de demonstração.

use app::seeders::SENHA_DEMONSTRACAO;
use app::tenant::{em_loja, na_plataforma};
use laravel::db;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

async fn entrar(app: &Application, email: &str) -> TestResponse {
    app.post("/login")
        .form([("email", email), ("password", SENHA_DEMONSTRACAO)])
        .await
}

async fn lancheria() -> laravel::Result<i64> {
    Ok(na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM lojas WHERE nome = 'Lancheria do Zé'")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("loja do seeder"))
}

async fn vendas_de_demonstracao(loja: i64) -> laravel::Result<i64> {
    em_loja(loja, async |tx| {
        db::query!(tx, "SELECT count(*) FROM vendas WHERE aparelho = 'demonstracao'")
            .scalar::<i64>()
            .await
            .map(|total| total.unwrap_or_default())
    })
    .await
}

#[laravel::test]
async fn tendencias_mostram_sacadas_e_o_demo_sai_inteiro(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = lancheria().await?;
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    app.get("/relatorios/tendencias")
        .with_cookies_from(&dono)
        .await
        .assert_inertia()
        .component("Relatorios/Tendencias")
        .has_count("meses", 12)
        .has_count("sacadas", 0);

    em_loja(ze, async |tx| {
        let usuario = app::cardapio::responsavel(tx).await?.expect("proprietário");
        app::demonstracao::popular(tx, ze, usuario, 90).await
    })
    .await?;
    assert!(vendas_de_demonstracao(ze).await? > 500);
    let nomes_repetidos = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "SELECT count(*) FROM (SELECT nome FROM clientes WHERE telefone LIKE '51900%'
                                   GROUP BY nome HAVING count(*) > 1) repetidos"
        )
        .scalar::<i64>()
        .await
    })
    .await?;
    assert_eq!(
        nomes_repetidos,
        Some(0),
        "cliente de demonstração com nome repetido na loja"
    );

    let pagina = app
        .get("/relatorios/tendencias")
        .with_cookies_from(&dono)
        .await
        .assert_inertia();
    let sacadas = pagina
        .prop("sacadas")
        .and_then(|valor| valor.as_array())
        .cloned()
        .unwrap();
    assert!(sacadas.len() >= 3, "{sacadas:?}");
    assert!(
        sacadas
            .iter()
            .any(|sacada| sacada.as_str().unwrap().contains("O pico é às")),
        "{sacadas:?}"
    );
    assert!(
        !pagina
            .prop("produtos")
            .and_then(|valor| valor.as_array())
            .unwrap()
            .is_empty()
    );

    // O contador vê o relatório, mas não o nome e o telefone dos clientes (D-42).
    assert!(pagina.prop("sumidos").and_then(|valor| valor.as_array()).is_some());
    let contador = entrar(&app, "contador@lancheiro.test").await;
    let contador = app
        .post("/lojas/ativa")
        .with_cookies_from(&contador)
        .form([("loja_id", ze.to_string())])
        .await;
    let do_contador = app
        .get("/relatorios/tendencias")
        .with_cookies_from(&contador)
        .await
        .assert_inertia();
    assert_eq!(do_contador.prop("sumidos"), Some(&serde_json::Value::Null));

    // O vendedor não vê o retrato da loja inteira.
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    app.get("/relatorios/tendencias")
        .with_cookies_from(&vendedor)
        .await
        .assert_forbidden();

    em_loja(ze, async |tx| app::demonstracao::apagar(tx).await).await?;
    assert_eq!(vendas_de_demonstracao(ze).await?, 0);
    let clientes = em_loja(ze, async |tx| {
        db::query!(tx, "SELECT count(*) FROM clientes WHERE telefone LIKE '51900%'")
            .scalar::<i64>()
            .await
    })
    .await?;
    assert_eq!(clientes, Some(0));
    Ok(())
}

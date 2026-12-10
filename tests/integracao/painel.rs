// H18: painel inicial com o nome da loja ativa e o próximo passo da loja vazia (RF-01).

use app::seeders::SENHA_DEMONSTRACAO;
use laravel::testing::prelude::*;

// CA2: a loja sem produtos recebe a contagem zerada (o painel mostra o próximo passo) e o nome dela.
// A Hamburgueria Centro não tem cardápio de exemplo; a Lancheria do Zé tem (H27).
#[laravel::test]
async fn painel_traz_o_nome_da_loja_e_a_loja_vazia(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let centro = app
        .post("/login")
        .form([
            ("email", "proprietario@hamburgueriacentro.test"),
            ("password", SENHA_DEMONSTRACAO),
        ])
        .await;

    let pagina = app
        .get("/")
        .with_cookies_from(&centro)
        .await
        .assert_ok()
        .assert_inertia();
    pagina
        .component("Painel/Index")
        .equals("auth.loja.nome", "Hamburgueria Centro")
        .equals("hoje.pedidos", 0)
        .missing("situacao")
        .deferred("default", &["situacao"]);
    pagina
        .load_deferred_props()
        .await
        .equals("situacao.produtos", 0)
        .equals("situacao.impressora_configurada", false);

    Ok(())
}

// O resumo de hoje conta o caixa aberto em qualquer aparelho da loja.
#[laravel::test]
async fn painel_mostra_o_caixa_aberto(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let sessao = app
        .post("/login")
        .form([
            ("email", "proprietario@hamburgueriacentro.test"),
            ("password", SENHA_DEMONSTRACAO),
        ])
        .await;
    app.get("/")
        .with_cookies_from(&sessao)
        .await
        .assert_inertia()
        .equals("hoje.caixa_aberto", false);

    app.post("/caixas")
        .with_cookies_from(&sessao)
        .json(&serde_json::json!({ "aparelho": "balcao", "valor_inicial_centavos": 10000 }))
        .await;
    app.get("/")
        .with_cookies_from(&sessao)
        .await
        .assert_inertia()
        .equals("hoje.caixa_aberto", true)
        .equals("hoje.pedidos", 0)
        .equals("hoje.vendas", 0);

    Ok(())
}

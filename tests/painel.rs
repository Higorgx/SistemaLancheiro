// H18: painel inicial com o nome da loja ativa e o próximo passo da loja vazia (RF-01).

mod comum;

use app::seeders::SENHA_DEMONSTRACAO;
use laravel::testing::prelude::*;

// CA2: a loja sem produtos recebe a contagem zerada (o painel mostra o próximo passo) e o nome dela.
#[laravel::test]
async fn painel_traz_o_nome_da_loja_e_a_loja_vazia(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = app
        .post("/login")
        .form([
            ("email", "proprietario@lancheriadoze.test"),
            ("password", SENHA_DEMONSTRACAO),
        ])
        .await;

    let pagina = app.get("/").with_cookies_from(&ze).await.assert_ok().assert_inertia();
    pagina
        .component("Painel/Index")
        .equals("auth.loja.nome", "Lancheria do Zé")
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

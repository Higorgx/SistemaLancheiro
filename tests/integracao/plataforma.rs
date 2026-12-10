//! Administrador da plataforma (início da F15, RF-22): só ele vê a lista de todas as lojas.

use crate::comum;

use app::plataforma;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

async fn entrar(app: &Application, email: &str) -> TestResponse {
    app.post("/login")
        .form([("email", email), ("password", "senha-forte-123")])
        .await
}

#[laravel::test]
async fn administrador_ve_todas_as_lojas(app: Application) -> laravel::Result<()> {
    let admin = comum::criar_usuario_com_senha("Admin", "admin@lancheiro.test").await?;
    plataforma::promover(admin.id).await?;
    plataforma::promover(admin.id).await?; // repetir não duplica
    let ze = comum::criar_usuario_com_senha("José", "ze@lancheria.test").await?;
    let loja_do_ze = comum::criar_loja("Lancheria do Zé").await?;
    comum::vincular(&ze, loja_do_ze.id, "Proprietário").await?;
    comum::criar_loja("Hamburgueria Centro").await?;
    let sessao = entrar(&app, "admin@lancheiro.test").await;

    app.get("/plataforma")
        .with_cookies_from(&sessao)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Plataforma/Lojas")
        .has_count("lojas", 2)
        .equals("lojas.0.nome", "Hamburgueria Centro")
        .equals("lojas.1.nome", "Lancheria do Zé")
        .equals("lojas.1.pessoas", 1);
    app.get("/lojas")
        .with_cookies_from(&sessao)
        .await
        .assert_inertia()
        .equals("administrador", true);
    Ok(())
}

#[laravel::test]
async fn proprietario_de_loja_nao_e_administrador(app: Application) -> laravel::Result<()> {
    let ze = comum::criar_usuario_com_senha("José", "ze@lancheria.test").await?;
    let loja = comum::criar_loja("Lancheria do Zé").await?;
    comum::vincular(&ze, loja.id, "Proprietário").await?;
    let sessao = entrar(&app, "ze@lancheria.test").await;

    app.get("/plataforma")
        .with_cookies_from(&sessao)
        .await
        .assert_forbidden();
    app.get("/lojas")
        .with_cookies_from(&sessao)
        .await
        .assert_inertia()
        .equals("administrador", false);
    app.get("/plataforma").await.assert_redirect_to("/login");
    Ok(())
}

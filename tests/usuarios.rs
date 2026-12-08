// H23: gestão de usuários e último proprietário (RF-19, RN-02).

mod comum;

use app::seeders::SENHA_DEMONSTRACAO;
use app::tenant::{em_loja, na_plataforma};
use laravel::db;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

async fn entrar(app: &Application, email: &str) -> TestResponse {
    app.post("/login")
        .form([("email", email), ("password", SENHA_DEMONSTRACAO)])
        .await
}

async fn loja_do_ze() -> laravel::Result<i64> {
    Ok(na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM lojas WHERE nome = 'Lancheria do Zé'")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("loja do Zé"))
}

async fn perfil(loja: i64, chave: &'static str) -> laravel::Result<i64> {
    Ok(em_loja(loja, async |tx| {
        db::query!(tx, "SELECT id FROM perfis WHERE chave = {chave}")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("perfil"))
}

/// (id do vínculo, chave do perfil, ativo) da pessoa na loja.
async fn vinculo(loja: i64, email: &'static str) -> laravel::Result<(i64, String, bool)> {
    let usuario = na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM users WHERE email = {email}")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("usuário");
    Ok(em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT v.id, p.chave, v.ativo FROM vinculos_loja_usuario v JOIN perfis p ON p.id = v.perfil_id
             WHERE v.usuario_id = {usuario}"
        )
        .select_as::<(i64, String, bool)>()
        .await
    })
    .await?
    .into_iter()
    .next()
    .expect("vínculo"))
}

async fn alterar(app: &Application, sessao: &TestResponse, vinculo: i64, perfil: i64, ativo: bool) -> TestResponse {
    app.put(&format!("/usuarios/{vinculo}"))
        .with_cookies_from(sessao)
        .json(&json!({ "perfil_id": perfil, "ativo": ativo }))
        .await
}

// CA1: o Proprietário muda o perfil e desativa o vínculo; quem foi desativado perde a loja.
#[laravel::test]
async fn proprietario_muda_perfil_e_desativa_vinculo(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = loja_do_ze().await?;
    let ze = entrar(&app, "proprietario@lancheriadoze.test").await;
    let (bruno, _, _) = vinculo(loja, "vendedor@lancheriadoze.test").await?;

    alterar(&app, &ze, bruno, perfil(loja, "gerente").await?, true)
        .await
        .assert_redirect_to("/usuarios");
    assert_eq!(
        vinculo(loja, "vendedor@lancheriadoze.test").await?,
        (bruno, "gerente".into(), true)
    );

    alterar(&app, &ze, bruno, perfil(loja, "gerente").await?, false)
        .await
        .assert_redirect_to("/usuarios");
    assert_eq!(
        vinculo(loja, "vendedor@lancheriadoze.test").await?,
        (bruno, "gerente".into(), false)
    );

    let desativado = entrar(&app, "vendedor@lancheriadoze.test").await;
    // Sem vínculo ativo, a pessoa não tem loja: Painel e PDV mandam para a escolha de loja.
    app.get("/")
        .with_cookies_from(&desativado)
        .await
        .assert_redirect_to("/lojas");
    app.get("/pdv")
        .with_cookies_from(&desativado)
        .await
        .assert_redirect_to("/lojas");
    app.get("/lojas")
        .with_cookies_from(&desativado)
        .await
        .assert_inertia()
        .has_count("lojas", 0);

    app.get("/usuarios")
        .with_cookies_from(&ze)
        .await
        .assert_inertia()
        .has_count("pessoas", 4)
        .equals("pessoas.2.ativo", false)
        .equals("pessoas.2.editavel", true);

    Ok(())
}

// CA2: o último proprietário não pode ser rebaixado nem desativado.
#[laravel::test]
async fn ultimo_proprietario_nao_sai(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = loja_do_ze().await?;
    let ze = entrar(&app, "proprietario@lancheriadoze.test").await;
    let (jose, _, _) = vinculo(loja, "proprietario@lancheriadoze.test").await?;
    let (ana, _, _) = vinculo(loja, "gerente@lancheriadoze.test").await?;
    let dono = perfil(loja, "proprietario").await?;
    let mensagem = [("perfil_id", "A loja precisa de pelo menos um Proprietário ativo.")];

    alterar(&app, &ze, jose, perfil(loja, "gerente").await?, true)
        .await
        .assert_invalid_messages(&mensagem);
    alterar(&app, &ze, jose, dono, false)
        .await
        .assert_invalid_messages(&mensagem);
    assert_eq!(
        vinculo(loja, "proprietario@lancheriadoze.test").await?,
        (jose, "proprietario".into(), true)
    );

    // Com outro proprietário ativo, o primeiro pode sair; o que sobra não.
    alterar(&app, &ze, ana, dono, true)
        .await
        .assert_redirect_to("/usuarios");
    alterar(&app, &ze, jose, dono, false)
        .await
        .assert_redirect_to("/usuarios");
    let ana_sessao = entrar(&app, "gerente@lancheriadoze.test").await;
    alterar(&app, &ana_sessao, ana, perfil(loja, "vendedor").await?, true)
        .await
        .assert_invalid_messages(&mensagem);
    assert_eq!(
        vinculo(loja, "gerente@lancheriadoze.test").await?,
        (ana, "proprietario".into(), true)
    );

    Ok(())
}

// CA3: o Gerente edita vendedores, mas não gerentes nem proprietários; vendedor não edita ninguém.
#[laravel::test]
async fn gerente_so_edita_vendedor(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = loja_do_ze().await?;
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    let (bruno, _, _) = vinculo(loja, "vendedor@lancheriadoze.test").await?;
    let (jose, _, _) = vinculo(loja, "proprietario@lancheriadoze.test").await?;
    let (ana, _, _) = vinculo(loja, "gerente@lancheriadoze.test").await?;
    let vendedor = perfil(loja, "vendedor").await?;

    alterar(&app, &gerente, bruno, vendedor, false)
        .await
        .assert_redirect_to("/usuarios");
    assert!(!vinculo(loja, "vendedor@lancheriadoze.test").await?.2);
    alterar(&app, &gerente, bruno, vendedor, true)
        .await
        .assert_redirect_to("/usuarios");

    // Promover vendedor a gerente, ou mexer em gerente e proprietário: 403.
    alterar(&app, &gerente, bruno, perfil(loja, "gerente").await?, true)
        .await
        .assert_forbidden();
    alterar(&app, &gerente, jose, vendedor, true).await.assert_forbidden();
    alterar(&app, &gerente, ana, vendedor, true).await.assert_forbidden();
    assert_eq!(
        vinculo(loja, "vendedor@lancheriadoze.test").await?,
        (bruno, "vendedor".into(), true)
    );
    assert_eq!(
        vinculo(loja, "proprietario@lancheriadoze.test").await?.1,
        "proprietario"
    );

    let pagina = app.get("/usuarios").with_cookies_from(&gerente).await.assert_inertia();
    pagina
        .equals("pessoas.0.editavel", false)
        .equals("pessoas.2.editavel", true);

    let vendedor_sessao = entrar(&app, "vendedor@lancheriadoze.test").await;
    alterar(&app, &vendedor_sessao, bruno, vendedor, false)
        .await
        .assert_forbidden();

    Ok(())
}

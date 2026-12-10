//! C-007 (D-28): quem já tem conta cria outra loja sem nova conta (RF-01).

use crate::comum;

use app::acesso::lojas_do_usuario;
use app::models::{ConfiguracaoLoja, Loja, Modelo, Perfil, Vinculo};
use app::tenant::{em_loja, na_plataforma};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

async fn entrar(app: &Application, email: &str) -> TestResponse {
    app.post("/login")
        .form([("email", email), ("password", "senha-forte-123")])
        .await
}

// A pessoa vira proprietária da loja nova, com os quatro perfis e o modelo escolhido, e a loja
// antiga continua com ela.
fn com_endereco<'a>(campos: &[(&'static str, &'a str)]) -> Vec<(&'static str, &'a str)> {
    let mut todos = campos.to_vec();
    todos.extend([
        ("endereco[cep]", "01310-100"),
        ("endereco[logradouro]", "Avenida Paulista"),
        ("endereco[numero]", "1000"),
        ("endereco[bairro]", "Bela Vista"),
        ("endereco[cidade]", "São Paulo"),
        ("endereco[uf]", "SP"),
    ]);
    todos
}

#[laravel::test]
async fn quem_tem_conta_cria_outra_loja_e_vira_proprietario(app: Application) -> laravel::Result<()> {
    let ze = comum::criar_usuario_com_senha("José Almeida", "ze@lancheria.test").await?;
    let antiga = comum::criar_loja("Lancheria do Zé").await?;
    comum::vincular(&ze, antiga.id, "Vendedor").await?;
    let sessao = entrar(&app, "ze@lancheria.test").await;

    app.get("/lojas")
        .with_cookies_from(&sessao)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Lojas/Escolher");
    app.get("/lojas/nova")
        .with_cookies_from(&sessao)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Lojas/Create");

    let resposta = app
        .post("/lojas")
        .with_cookies_from(&sessao)
        .form(com_endereco(&[("loja", "  Zé Delivery  "), ("modelo", "so_delivery")]))
        .await;
    resposta.assert_redirect_to("/");

    let nova = na_plataforma(async |_| Loja::query().filter(Loja::nome.eq("Zé Delivery")).first().await)
        .await?
        .expect("loja nova");
    let usuario_id = ze.id as i64;
    let (perfis, vinculo, configuracao) = em_loja(nova.id, async |_| {
        let perfis = Perfil::query().order_by(Perfil::id.asc()).get().await?;
        let vinculo = Vinculo::query()
            .filter(Vinculo::usuario_id.eq(usuario_id))
            .first()
            .await?;
        Ok((perfis, vinculo, ConfiguracaoLoja::query().first().await?))
    })
    .await?;
    let chaves: Vec<_> = perfis
        .iter()
        .map(|perfil| perfil.chave.as_deref().unwrap_or(""))
        .collect();
    assert_eq!(chaves, ["proprietario", "gerente", "vendedor", "contador"]);
    assert_eq!(vinculo.expect("vínculo").perfil_id, perfis[0].id);
    assert_eq!(configuracao.expect("configuração").modelo, Modelo::SoDelivery);

    let lojas: Vec<_> = lojas_do_usuario(ze.id)
        .await?
        .into_iter()
        .map(|loja| loja.nome)
        .collect();
    assert_eq!(lojas, ["Lancheria do Zé", "Zé Delivery"]);

    // Já entra na loja nova, como proprietário: abre a configuração dela.
    app.get("/configuracoes")
        .with_cookies_from(&resposta)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("nome", "Zé Delivery");

    Ok(())
}

// Nome vazio e modelo inexistente não criam nada; visitante vai para o login.
#[laravel::test]
async fn loja_nova_exige_nome_modelo_e_conta(app: Application) -> laravel::Result<()> {
    comum::criar_usuario_com_senha("José Almeida", "ze@lancheria.test").await?;
    let sessao = entrar(&app, "ze@lancheria.test").await;

    app.post("/lojas")
        .with_cookies_from(&sessao)
        .form(com_endereco(&[("loja", ""), ("modelo", "nao_existe")]))
        .await
        .assert_invalid(&["loja", "modelo"]);

    app.post("/lojas")
        .form(com_endereco(&[("loja", "Loja Fantasma"), ("modelo", "so_delivery")]))
        .await
        .assert_redirect_to("/login");
    app.get("/lojas/nova").await.assert_redirect_to("/login");

    let total = na_plataforma(async |_| Loja::query().count().await).await?;
    assert_eq!(total, 0);

    Ok(())
}

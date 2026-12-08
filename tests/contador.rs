// H21: contador em várias lojas com o mesmo login (RF-19 CA3).

mod comum;

use app::convites::ConviteParaLoja;
use app::lojas::{self, Cadastro, NovaLoja};
use app::models::Modelo;
use app::seeders::SENHA_DEMONSTRACAO;
use app::tenant::{em_loja, na_plataforma};
use laravel::db;
use laravel::hash::Password;
use laravel::mail;
use laravel::testing::prelude::*;

async fn usuarios() -> laravel::Result<Option<i64>> {
    na_plataforma(async |tx| db::query!(tx, "SELECT count(*) FROM users").scalar::<i64>().await).await
}

async fn loja_chamada(nome: &'static str) -> laravel::Result<i64> {
    Ok(na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM lojas WHERE nome = {nome}")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("loja"))
}

// CA1 e CA2: o convite de contador aceito pelo login que já existe vincula a loja nova sem criar
// usuário; o contador troca de loja e só vê a loja ativa.
#[laravel::test]
async fn contador_atende_varias_lojas_com_o_mesmo_login(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let fila = mail::fake();
    let senha = Password::from("senha-da-loja".to_string());
    let Cadastro::Criada { loja: nova, .. } = lojas::criar(NovaLoja {
        nome_pessoa: "Paula Ribeiro",
        email: "paula@lanches.test",
        senha: &senha,
        nome_loja: "Lanches da Paula",
        modelo: Modelo::SoDelivery,
    })
    .await?
    else {
        panic!("cadastro recusado");
    };
    let paula = app
        .post("/login")
        .form([("email", "paula@lanches.test"), ("password", "senha-da-loja")])
        .await;
    let nova_id = nova.id;
    let contador_perfil = em_loja(nova_id, async |tx| {
        db::query!(tx, "SELECT id FROM perfis WHERE chave = 'contador'")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("perfil contador");

    app.post("/convites")
        .with_cookies_from(&paula)
        .form([
            ("email", "contador@lancheiro.test".to_string()),
            ("perfil_id", contador_perfil.to_string()),
        ])
        .await
        .assert_redirect_to("/usuarios");
    let url = fila.queued::<ConviteParaLoja>()[0].mailable().url.clone();
    let caminho = &url[url.find("/convites/").unwrap()..];

    let antes = usuarios().await?;
    app.get(caminho)
        .await
        .assert_inertia()
        .equals("convite.tem_conta", true);
    let contador = app.post(caminho).form([("password", SENHA_DEMONSTRACAO)]).await;
    contador.assert_redirect_to("/");
    assert_eq!(usuarios().await?, antes, "não cria outro usuário");

    // As três lojas aparecem para o mesmo login; a ativa é a nova.
    let ze = loja_chamada("Lancheria do Zé").await?;
    app.get("/")
        .with_cookies_from(&contador)
        .await
        .assert_inertia()
        .has_count("auth.lojas", 3)
        .equals("auth.loja.nome", "Lanches da Paula")
        .equals("auth.perfil.chave", "contador");

    // Dado de outra loja não aparece na loja ativa: uma comanda com falha só na Lancheria do Zé.
    em_loja(ze, async |tx| {
        db::query!(
            tx,
            "INSERT INTO documentos_impressao (tenant_id, tipo, conteudo, estado, created_at, updated_at)
             VALUES ({ze}, 'comanda', 'Pedido 1', 'falha', now(), now())"
        )
        .insert()
        .await
    })
    .await?;
    let na_nova = app.get("/").with_cookies_from(&contador).await.assert_inertia();
    na_nova
        .load_deferred_props()
        .await
        .equals("situacao.falhas_de_impressao", 0);

    let na_ze = app
        .post("/lojas/ativa")
        .with_cookies_from(&contador)
        .form([("loja_id", ze.to_string())])
        .await;
    let pagina = app.get("/").with_cookies_from(&na_ze).await.assert_inertia();
    pagina.equals("auth.loja.nome", "Lancheria do Zé");
    pagina
        .load_deferred_props()
        .await
        .equals("situacao.falhas_de_impressao", 1);

    Ok(())
}

//! Esqueci minha senha: link por e-mail, código do segundo fator e pedido ao suporte.

use app::http::handlers::pedidos_de_ajuda::AjudaParaEntrar;
use app::http::handlers::senhas_esquecidas::RedefinirSenha;
use app::seeders::SENHA_DEMONSTRACAO;
use app::tenant::na_plataforma;
use laravel::db;
use laravel::mail;
use laravel::testing::prelude::*;

const EMAIL: &str = "vendedor@lancheriadoze.test";
const NOVA: &str = "outra-senha-forte-123";

async fn id_de(email: &str) -> laravel::Result<u64> {
    Ok(na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM users WHERE email = {email}")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("pessoa do seeder") as u64)
}

/// Login com a senha: erro volta ao /login (de onde veio); acerto vai para dentro.
async fn entra_com(app: &Application, senha: &str) -> bool {
    let login = app
        .post("/login")
        .header("referer", "/login")
        .form([("email", EMAIL), ("password", senha)])
        .await;
    login
        .headers()
        .get("location")
        .is_some_and(|destino| destino != "/login")
}

#[laravel::test]
async fn link_por_email_troca_a_senha_uma_vez(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let fila = mail::fake();
    app.post("/esqueci-a-senha")
        .header("referer", "/esqueci-a-senha")
        .form([("email", EMAIL)])
        .await
        .assert_redirect();
    // E-mail sem conta: mesma resposta, nada na fila.
    app.post("/esqueci-a-senha")
        .header("referer", "/esqueci-a-senha")
        .form([("email", "ninguem@lancheiro.test")])
        .await
        .assert_redirect();
    let emails = fila.queued::<RedefinirSenha>();
    assert_eq!(emails.len(), 1);
    let url = emails[0].mailable().url.clone();
    let caminho = &url[url.find("/redefinir-senha/").expect("link de troca")..];
    let token = caminho
        .trim_start_matches("/redefinir-senha/")
        .split('?')
        .next()
        .unwrap()
        .to_string();

    app.get(caminho).await.assert_ok();
    let troca = [
        ("token", token.as_str()),
        ("email", EMAIL),
        ("password", NOVA),
        ("password_confirmation", NOVA),
    ];
    app.post("/redefinir-senha")
        .form(troca)
        .await
        .assert_redirect_to("/login");
    assert!(entra_com(&app, NOVA).await);
    assert!(!entra_com(&app, SENHA_DEMONSTRACAO).await);
    // O link vale uma vez só.
    app.post("/redefinir-senha")
        .form(troca)
        .await
        .assert_invalid(&["email"]);
    Ok(())
}

#[laravel::test]
async fn codigo_do_segundo_fator_troca_a_senha(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let trocar = async |codigo: &str| {
        app.post("/esqueci-a-senha/codigo")
            .header("referer", "/esqueci-a-senha")
            .form([
                ("email", EMAIL),
                ("codigo", codigo),
                ("password", NOVA),
                ("password_confirmation", NOVA),
            ])
            .await
    };
    // Sem segundo fator ligado, o código não serve: vale o link por e-mail.
    trocar("123456").await.assert_invalid(&["codigo"]);

    let segredo = app::segundo_fator::gerar_segredo();
    app::segundo_fator::ativar(id_de(EMAIL).await?, &segredo, 0).await?;
    trocar("000000").await.assert_invalid(&["codigo"]);
    assert!(entra_com(&app, SENHA_DEMONSTRACAO).await);

    let codigo = app::segundo_fator::codigo_agora(&segredo).expect("código");
    trocar(&codigo).await.assert_redirect_to("/login");
    // O login continua pedindo o código depois da senha nova.
    app.post("/login")
        .form([("email", EMAIL), ("password", NOVA)])
        .await
        .assert_redirect_to("/login/codigo");
    // O mesmo código não troca de novo.
    trocar(&codigo).await.assert_invalid(&["codigo"]);
    Ok(())
}

#[laravel::test]
async fn pedido_de_ajuda_vai_para_a_equipe_da_plataforma(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let fila = mail::fake();
    app::plataforma::promover(id_de("proprietario@lancheriadoze.test").await?).await?;
    app.post("/pedidos-de-ajuda")
        .header("referer", "/esqueci-a-senha")
        .form([
            ("nome", "Bruno Lima"),
            ("contato", "(11) 90000-0000"),
            ("mensagem", "Perdi o celular e o e-mail antigo."),
        ])
        .await
        .assert_redirect();
    fila.assert_queued_where::<AjudaParaEntrar>(|email| {
        email.mailable().nome == "Bruno Lima" && email.has_to("proprietario@lancheriadoze.test")
    });
    Ok(())
}

// H25: segundo fator opcional para o proprietário (RNF-12, RF-19).

use app::seeders::SENHA_DEMONSTRACAO;
use std::sync::Mutex;

use app::http::handlers::codigos_por_email::CodigoParaEntrar;
use app::models::User;
use app::segundo_fator::{COOKIE_APARELHO, codigo_agora, lembrar_aparelho};
use app::tenant::na_plataforma;
use laravel::db;
use laravel::mail;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

const ZE: &str = "proprietario@lancheriadoze.test";

async fn entrar(app: &Application, email: &str) -> TestResponse {
    app.post("/login")
        .form([("email", email), ("password", SENHA_DEMONSTRACAO)])
        .await
}

/// Código de 6 dígitos que não é o atual (para o teste de código errado).
fn errado(certo: &str) -> String {
    format!("{:06}", (certo.parse::<u32>().unwrap() + 1) % 1_000_000)
}

/// Ativa o fator pela tela e devolve o segredo que o aplicativo recebeu e o código que ativou.
async fn ativar(app: &Application, sessao: &TestResponse) -> (String, String) {
    let pagina = app
        .get("/seguranca")
        .with_cookies_from(sessao)
        .await
        .assert_ok()
        .assert_inertia();
    pagina.component("Seguranca/Edit").equals("ativo", false);
    let segredo = pagina
        .prop("segredo")
        .and_then(|valor| valor.as_str())
        .unwrap()
        .to_string();
    assert!(
        pagina
            .prop("uri")
            .and_then(|valor| valor.as_str())
            .unwrap()
            .starts_with("otpauth://totp/Lancheiro:")
    );

    let certo = codigo_agora(&segredo).unwrap();
    app.post("/seguranca/segundo-fator")
        .with_cookies_from(sessao)
        .form([("codigo", errado(&certo))])
        .await
        .assert_invalid(&["codigo"]);
    app.post("/seguranca/segundo-fator")
        .with_cookies_from(sessao)
        .form([("codigo", certo.clone())])
        .await
        .assert_redirect_to("/seguranca");
    (segredo, certo)
}

// CA1: o Proprietário ativa o código do aplicativo confirmando um código válido.
#[laravel::test]
async fn proprietario_ativa_com_um_codigo_valido(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = entrar(&app, ZE).await;
    let (segredo, _) = ativar(&app, &ze).await;

    app.get("/seguranca")
        .with_cookies_from(&ze)
        .await
        .assert_inertia()
        .equals("ativo", true)
        .missing("segredo");
    let guardado = na_plataforma(async |tx| {
        db::query!(tx, "SELECT totp_segredo FROM users WHERE email = {ZE}")
            .scalar::<String>()
            .await
    })
    .await?
    .expect("segredo guardado");
    assert!(!guardado.contains(&segredo), "o segredo fica cifrado no banco");

    Ok(())
}

// CA2: com o fator ativo, o login pede o código e recusa código errado (e código repetido).
#[laravel::test]
async fn login_pede_o_codigo_e_recusa_o_errado(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = entrar(&app, ZE).await;
    let (_, usado) = ativar(&app, &ze).await;

    let senha_certa = entrar(&app, ZE).await;
    senha_certa.assert_redirect_to("/login/codigo").assert_guest();
    app.get("/")
        .with_cookies_from(&senha_certa)
        .await
        .assert_redirect_to("/login");
    app.get("/login/codigo")
        .with_cookies_from(&senha_certa)
        .await
        .assert_inertia()
        .component("Auth/Codigo");

    app.post("/login/codigo")
        .with_cookies_from(&senha_certa)
        .form([("codigo", errado(&usado))])
        .await
        .assert_invalid_messages(&[(
            "codigo",
            "Código errado ou vencido. Confira o aplicativo ou o e-mail e tente de novo.",
        )])
        .assert_guest();
    // O código que ativou o fator já foi usado: não serve para entrar.
    app.post("/login/codigo")
        .with_cookies_from(&senha_certa)
        .form([("codigo", usado)])
        .await
        .assert_invalid(&["codigo"])
        .assert_guest();

    // Sem passar pela senha, a tela do código volta para o login.
    app.get("/login/codigo").await.assert_redirect_to("/login");
    app.post("/login/codigo")
        .form([("codigo", "123456")])
        .await
        .assert_redirect_to("/login");

    Ok(())
}

// CA2: o código válido e ainda não usado abre a sessão.
#[laravel::test]
async fn codigo_novo_abre_a_sessao(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = entrar(&app, ZE).await;
    let (segredo, _) = ativar(&app, &ze).await;
    // Marca o passo da ativação como antigo para o código atual valer de novo neste teste.
    na_plataforma(async |tx| {
        db::query!(
            tx,
            "UPDATE users SET totp_ultimo_passo = totp_ultimo_passo - 5 WHERE email = {ZE}"
        )
        .update()
        .await
    })
    .await?;

    let senha_certa = entrar(&app, ZE).await;
    let codigo = codigo_agora(&segredo).unwrap();
    let dentro = app
        .post("/login/codigo")
        .with_cookies_from(&senha_certa)
        .form([("codigo", codigo)])
        .await;
    dentro.assert_redirect_to("/");
    app.get("/")
        .with_cookies_from(&dentro)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("auth.usuario.nome", "José Almeida");

    Ok(())
}

// CA3: os outros perfis não são obrigados a usar o fator e nem veem a ativação.
#[laravel::test]
async fn outros_perfis_entram_sem_codigo(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    for email in ["gerente@lancheriadoze.test", "vendedor@lancheriadoze.test"] {
        let sessao = entrar(&app, email).await;
        sessao.assert_redirect_to("/");
        app.get("/seguranca")
            .with_cookies_from(&sessao)
            .await
            .assert_forbidden();
        app.post("/seguranca/segundo-fator")
            .with_cookies_from(&sessao)
            .form([("codigo", "123456")])
            .await
            .assert_forbidden();
    }
    // O Proprietário sem o fator também entra só com a senha.
    entrar(&app, ZE).await.assert_redirect_to("/");

    Ok(())
}

// Perdeu o aplicativo (pedido do usuário, 2026-12-10): o código por e-mail entra no lugar, um pedido
// por minuto. "Lembrar deste aparelho" deixa só a senha por 30 dias, até o segredo mudar.
#[laravel::test]
async fn codigo_por_email_e_aparelho_lembrado(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = entrar(&app, ZE).await;
    let (segredo, _) = ativar(&app, &ze).await;
    let fila = mail::fake();

    let senha_certa = entrar(&app, ZE).await;
    senha_certa.assert_redirect_to("/login/codigo");
    app.get("/login/codigo")
        .with_cookies_from(&senha_certa)
        .await
        .assert_inertia()
        .equals("pode_lembrar", true);
    let pedir = || {
        app.post("/login/codigo-por-email")
            .with_cookies_from(&senha_certa)
            .header("referer", "/login/codigo")
    };
    pedir().await.assert_redirect_to("/login/codigo");
    pedir().await.assert_invalid_messages(&[(
        "codigo",
        "Já mandamos um código há pouco. Espere um minuto para pedir outro.",
    )]);
    let codigo = Mutex::new(String::new());
    fila.assert_queued_where::<CodigoParaEntrar>(|email| {
        *codigo.lock().unwrap() = email.mailable().codigo.clone();
        true
    });
    let codigo = codigo.into_inner().unwrap();
    assert_eq!(codigo.len(), 6);

    let dentro = app
        .post("/login/codigo")
        .with_cookies_from(&senha_certa)
        .form([("codigo", codigo.as_str()), ("lembrar_aparelho", "1")])
        .await;
    dentro.assert_redirect_to("/").assert_authenticated();
    dentro.assert_cookie_present(COOKIE_APARELHO);

    // No aparelho lembrado, só a senha; com outra pessoa no cookie ou vencido, o código volta.
    let id = User::query().filter(User::email.eq(ZE)).first().await?.unwrap().id;
    let lembrado = lembrar_aparelho(id, &segredo).unwrap();
    let com_cookie = |valor: String| {
        app.post("/login")
            .cookie(COOKIE_APARELHO, &valor)
            .form([("email", ZE), ("password", SENHA_DEMONSTRACAO)])
    };
    com_cookie(lembrado.clone())
        .await
        .assert_redirect_to("/")
        .assert_authenticated();
    com_cookie(lembrado.replacen(&id.to_string(), "999999", 1))
        .await
        .assert_redirect_to("/login/codigo");
    let partes: Vec<&str> = lembrado.split('|').collect();
    com_cookie(format!("{id}|1|{}", partes[2]))
        .await
        .assert_redirect_to("/login/codigo");
    // Trocar o segredo esquece o aparelho.
    let novo = app::segundo_fator::gerar_segredo();
    app::segundo_fator::ativar(id, &novo, 0).await?;
    com_cookie(lembrado).await.assert_redirect_to("/login/codigo");
    Ok(())
}

// "Manter conectado" na senha deixa o cookie de lembrar; sem marcar, não deixa.
#[laravel::test]
async fn manter_conectado_deixa_o_cookie_de_lembrar(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let vendedor = "vendedor@lancheriadoze.test";
    let marcado = app
        .post("/login")
        .form([("email", vendedor), ("password", SENHA_DEMONSTRACAO), ("lembrar", "1")])
        .await;
    marcado.assert_authenticated();
    let lembrar = marcado
        .headers()
        .get_all("set-cookie")
        .iter()
        .any(|cookie| cookie.to_str().unwrap_or("").starts_with("remember_"));
    assert!(lembrar, "sem cookie de lembrar");

    let sem_marcar = app
        .post("/login")
        .form([("email", vendedor), ("password", SENHA_DEMONSTRACAO)])
        .await;
    let lembrar = sem_marcar
        .headers()
        .get_all("set-cookie")
        .iter()
        .any(|cookie| cookie.to_str().unwrap_or("").starts_with("remember_"));
    assert!(!lembrar, "cookie de lembrar sem marcar");
    Ok(())
}

use crate::comum;

use app::tenant::em_loja;
use comum::*;
use laravel::db;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

const SENHA: &str = "senha-forte-123";

async fn entrar(app: &Application, email: &str, senha: &str) -> TestResponse {
    app.post("/login").form([("email", email), ("password", senha)]).await
}

// CA1: senha com hash bcrypt; senha errada não entra e mostra erro no campo.
#[laravel::test]
async fn senha_fica_com_hash_e_senha_errada_nao_entra(app: Application) -> laravel::Result<()> {
    let usuario = criar_usuario_com_senha("Ana", "ana@lancheria.test").await?;
    let loja = criar_loja("Lancheria do Zé").await?;
    vincular(&usuario, loja.id, "Vendedor").await?;

    let email = usuario.email.clone();
    let hash = db::query!("SELECT password FROM users WHERE email = {email}")
        .scalar::<String>()
        .await?
        .unwrap();
    assert!(hash.starts_with("$2"), "senha sem bcrypt");
    assert!(!hash.contains(SENHA));

    entrar(&app, &usuario.email, "senha-errada")
        .await
        .assert_redirect()
        .assert_invalid_messages(&[("email", "E-mail ou senha incorretos.")])
        .assert_guest();

    entrar(&app, "ANA@lancheria.test", SENHA)
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&usuario);

    Ok(())
}

// CA2: 5 falhas em um minuto para o mesmo e-mail e IP; a próxima tentativa recebe 429.
#[laravel::test]
async fn cinco_falhas_bloqueiam_a_proxima_tentativa(app: Application) -> laravel::Result<()> {
    let usuario = criar_usuario_com_senha("Ana", "ana@lancheria.test").await?;

    for _ in 0..5 {
        entrar(&app, &usuario.email, "senha-errada").await.assert_redirect();
    }
    entrar(&app, &usuario.email, SENHA)
        .await
        .assert_status(429)
        .assert_guest();

    // Outro e-mail não herda o bloqueio.
    let outro = criar_usuario_com_senha("Beto", "beto@lancheria.test").await?;
    entrar(&app, &outro.email, SENHA)
        .await
        .assert_redirect()
        .assert_authenticated_as(&outro);

    // Depois de um minuto o bloqueio acaba.
    app.travel(61.seconds());
    entrar(&app, &usuario.email, SENHA)
        .await
        .assert_redirect()
        .assert_authenticated_as(&usuario);

    Ok(())
}

fn app_atras_de_balanceador() -> Application {
    app::testing::configure()
        .with_env("PROXIES_CONFIAVEIS", "10.0.0.0/8")
        .create()
}

// CA2 atrás de um balanceador: o bloqueio é do cliente de verdade, não do IP do balanceador.
#[laravel::test(app = app_atras_de_balanceador)]
async fn atras_do_balanceador_o_bloqueio_vale_so_para_quem_errou(app: Application) -> laravel::Result<()> {
    let usuario = criar_usuario_com_senha("Ana", "ana@lancheria.test").await?;
    let tentar = |cliente: &'static str, senha: &'static str| {
        app.post("/login")
            .with_ip([10, 0, 0, 5])
            .header("x-forwarded-for", cliente)
            .form([("email", "ana@lancheria.test"), ("password", senha)])
    };

    for _ in 0..5 {
        tentar("203.0.113.7", "senha-errada").await.assert_redirect();
    }
    tentar("203.0.113.7", SENHA).await.assert_status(429);
    tentar("198.51.100.9", SENHA)
        .await
        .assert_redirect()
        .assert_authenticated_as(&usuario);

    Ok(())
}

// CA3: o logout encerra a sessão no servidor: o cookie antigo deixa de valer.
#[laravel::test]
async fn logout_encerra_a_sessao_no_servidor(app: Application) -> laravel::Result<()> {
    let usuario = criar_usuario_com_senha("Ana", "ana@lancheria.test").await?;
    let loja = criar_loja("Lancheria do Zé").await?;
    vincular(&usuario, loja.id, "Vendedor").await?;

    let login = entrar(&app, &usuario.email, SENHA).await;
    app.get("/").with_cookies_from(&login).await.assert_ok();

    app.post("/logout")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/login")
        .assert_guest();
    app.get("/")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/login");

    Ok(())
}

// CA3: a sessão expira depois de SESSION_LIFETIME minutos sem uso; usar renova o prazo.
#[laravel::test]
async fn sessao_expira_por_inatividade_e_uso_renova(app: Application) -> laravel::Result<()> {
    let usuario = criar_usuario_com_senha("Ana", "ana@lancheria.test").await?;
    let loja = criar_loja("Lancheria do Zé").await?;
    vincular(&usuario, loja.id, "Vendedor").await?;
    let minutos: i64 = laravel::config().session.lifetime.as_secs() as i64 / 60;

    let parada = entrar(&app, &usuario.email, SENHA).await;
    let em_uso = entrar(&app, &usuario.email, SENHA).await;

    app.travel((minutos - 1).minutes());
    let renovada = app.get("/").with_cookies_from(&em_uso).await;
    renovada.assert_ok();
    app.travel(2.minutes());

    app.get("/")
        .with_cookies_from(&parada)
        .await
        .assert_redirect_to("/login");
    app.get("/").with_cookies_from(&renovada).await.assert_ok();

    Ok(())
}

// CA4: com vínculo em duas lojas, o usuário troca a loja ativa e deixa de ver dados da anterior.
#[laravel::test]
async fn usuario_com_duas_lojas_troca_a_loja_ativa(app: Application) -> laravel::Result<()> {
    let usuario = criar_usuario_com_senha("Carla", "carla@contabil.test").await?;
    let ze = criar_loja("Lancheria do Zé").await?;
    let centro = criar_loja("Hamburgueria Centro").await?;
    vincular(&usuario, ze.id, "Proprietário").await?;
    vincular(&usuario, centro.id, "Contador").await?;

    let login = entrar(&app, &usuario.email, SENHA).await;
    login.assert_redirect_to("/lojas");
    app.get("/")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/lojas");
    app.get("/lojas")
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .component("Lojas/Escolher")
        .has_count("lojas", 2);

    let na_ze = app
        .post("/lojas/ativa")
        .with_cookies_from(&login)
        .form([("loja_id", ze.id.to_string())])
        .await;
    na_ze.assert_redirect_to("/");
    app.get("/")
        .with_cookies_from(&na_ze)
        .await
        .assert_inertia()
        .component("Painel/Index")
        .equals("auth.loja.nome", "Lancheria do Zé")
        .equals("auth.perfil.nome", "Proprietário");

    let no_centro = app
        .post("/lojas/ativa")
        .with_cookies_from(&na_ze)
        .form([("loja_id", centro.id.to_string())])
        .await;
    app.get("/")
        .with_cookies_from(&no_centro)
        .await
        .assert_inertia()
        .equals("auth.loja.nome", "Hamburgueria Centro")
        .equals("auth.perfil.nome", "Contador");

    Ok(())
}

// CA5: loja sem vínculo responde 404; rota de loja sem login vai para /login.
#[laravel::test]
async fn loja_sem_vinculo_responde_404_e_rota_sem_login_vai_para_o_login(app: Application) -> laravel::Result<()> {
    app.get("/pdv").await.assert_redirect_to("/login");
    app.get("/").await.assert_redirect_to("/login");

    let usuario = criar_usuario_com_senha("Ana", "ana@lancheria.test").await?;
    let ze = criar_loja("Lancheria do Zé").await?;
    let outra = criar_loja("Hamburgueria Centro").await?;
    vincular(&usuario, ze.id, "Vendedor").await?;

    let login = entrar(&app, &usuario.email, SENHA).await;
    login.assert_redirect_to("/");
    app.post("/lojas/ativa")
        .with_cookies_from(&login)
        .form([("loja_id", outra.id.to_string())])
        .await
        .assert_not_found();

    // Vínculo desativado tira o acesso já na requisição seguinte.
    let usuario_id = usuario.id as i64;
    em_loja(ze.id, async |tx| {
        db::query!(
            tx,
            "UPDATE vinculos_loja_usuario SET ativo = false WHERE usuario_id = {usuario_id}"
        )
        .update()
        .await
    })
    .await?;
    app.get("/pdv")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/lojas");

    Ok(())
}

// Matriz de permissões: o Contador não vende, então o PDV não abre para ele; quem vende abre.
#[laravel::test]
async fn pdv_abre_para_quem_vende_e_nao_para_o_contador(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = app::tenant::na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM lojas WHERE nome = 'Lancheria do Zé'")
            .scalar::<i64>()
            .await
    })
    .await?
    .unwrap();

    let contador = entrar(&app, "contador@lancheiro.test", app::seeders::SENHA_DEMONSTRACAO).await;
    let na_ze = app
        .post("/lojas/ativa")
        .with_cookies_from(&contador)
        .form([("loja_id", ze.to_string())])
        .await;
    app.get("/pdv").with_cookies_from(&na_ze).await.assert_forbidden();

    let vendedor = entrar(&app, "vendedor@lancheriadoze.test", app::seeders::SENHA_DEMONSTRACAO).await;
    app.get("/pdv")
        .with_cookies_from(&vendedor)
        .await
        .assert_ok()
        .assert_inertia()
        .component("PDV/Index")
        .equals("auth.usuario.nome", "Bruno Lima")
        .equals("auth.perfil.chave", "vendedor");

    Ok(())
}

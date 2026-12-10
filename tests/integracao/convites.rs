// H20: convite por e-mail e aceite (RF-19).

use app::convites::ConviteParaLoja;
use app::seeders::SENHA_DEMONSTRACAO;
use app::tenant::{em_loja, na_plataforma};
use laravel::db;
use laravel::mail;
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
    .expect("perfil padrão"))
}

/// Convida e devolve o caminho do link que foi no e-mail.
async fn convidar(
    app: &Application,
    sessao: &TestResponse,
    email: &str,
    perfil_id: i64,
    fila: &mail::MailFake,
) -> String {
    app.post("/convites")
        .with_cookies_from(sessao)
        .form([("email", email.to_string()), ("perfil_id", perfil_id.to_string())])
        .await
        .assert_redirect_to("/usuarios");
    let url = fila
        .queued::<ConviteParaLoja>()
        .last()
        .expect("convite na fila")
        .mailable()
        .url
        .clone();
    url[url.find("/convites/").expect("caminho do convite")..].to_string()
}

async fn vinculo(loja: i64, email: &'static str) -> laravel::Result<Option<(String, bool)>> {
    let usuario = na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM users WHERE email = {email}")
            .scalar::<i64>()
            .await
    })
    .await?;
    let Some(usuario) = usuario else { return Ok(None) };
    em_loja(loja, async |tx| {
        Ok(db::query!(
            tx,
            "SELECT p.chave, v.ativo FROM vinculos_loja_usuario v JOIN perfis p ON p.id = v.perfil_id
             WHERE v.usuario_id = {usuario}"
        )
        .select_as::<(String, bool)>()
        .await?
        .into_iter()
        .next())
    })
    .await
}

// CA1: o Proprietário convida com perfil; token aleatório com validade, só o hash no banco; e-mail pela fila.
#[laravel::test]
async fn proprietario_convida_e_o_email_vai_pela_fila(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let fila = mail::fake();
    let loja = loja_do_ze().await?;
    let ze = entrar(&app, "proprietario@lancheriadoze.test").await;

    let caminho = convidar(&app, &ze, "Nova@Pessoa.test", perfil(loja, "gerente").await?, &fila).await;

    fila.assert_queued_where::<ConviteParaLoja>(|convite| {
        convite.has_to("nova@pessoa.test")
            && convite.mailable().loja == "Lancheria do Zé"
            && convite.mailable().perfil == "Gerente"
    });
    let segredo = caminho.rsplit('/').next().unwrap().to_string();
    assert!(segredo.len() >= 40, "token curto: {segredo}");
    let (hash, dias) = em_loja(loja, async |tx| {
        let linha = db::query!(
            tx,
            "SELECT token_hash, extract(day FROM expira_em - created_at)::int8 AS dias FROM convites"
        )
        .select_as::<(String, i64)>()
        .await?;
        Ok(linha.into_iter().next().expect("convite gravado"))
    })
    .await?;
    assert_ne!(hash, segredo, "o banco não guarda o token");
    assert_eq!(hash, app::impressao::hash_do_segredo(&segredo));
    assert_eq!(dias, 7);

    // Dois convites nunca têm o mesmo token.
    let outro = convidar(&app, &ze, "outra@pessoa.test", perfil(loja, "vendedor").await?, &fila).await;
    assert_ne!(caminho, outro);

    Ok(())
}

// CA2: aceite com token válido cria a conta ou vincula a conta que já existe, com o perfil do convite.
#[laravel::test]
async fn aceite_cria_conta_nova_ou_vincula_a_existente(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let fila = mail::fake();
    let loja = loja_do_ze().await?;
    let ze = entrar(&app, "proprietario@lancheriadoze.test").await;

    let caminho = convidar(&app, &ze, "nova@pessoa.test", perfil(loja, "vendedor").await?, &fila).await;
    app.get(&caminho)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Convites/Aceitar")
        .equals("convite.loja", "Lancheria do Zé")
        .equals("convite.tem_conta", false);
    let aceite = app
        .post(&caminho)
        .form([("nome", "Paula Ribeiro"), ("password", "senha-da-paula")])
        .await;
    aceite.assert_redirect_to("/");
    assert_eq!(
        vinculo(loja, "nova@pessoa.test").await?,
        Some(("vendedor".into(), true))
    );
    app.get("/")
        .with_cookies_from(&aceite)
        .await
        .assert_inertia()
        .equals("auth.usuario.nome", "Paula Ribeiro")
        .equals("auth.perfil.chave", "vendedor");

    // Conta existente (a proprietária da outra loja): pede a senha dela e não cria outro usuário.
    let caminho = convidar(
        &app,
        &ze,
        "proprietario@hamburgueriacentro.test",
        perfil(loja, "gerente").await?,
        &fila,
    )
    .await;
    let usuarios = na_plataforma(async |tx| db::query!(tx, "SELECT count(*) FROM users").scalar::<i64>().await).await?;
    app.post(&caminho)
        .form([("password", "senha-errada-123")])
        .await
        .assert_invalid_messages(&[("password", "Senha incorreta para esta conta.")]);
    app.post(&caminho)
        .form([("password", SENHA_DEMONSTRACAO)])
        .await
        .assert_redirect_to("/");
    assert_eq!(
        vinculo(loja, "proprietario@hamburgueriacentro.test").await?,
        Some(("gerente".into(), true))
    );
    let depois = na_plataforma(async |tx| db::query!(tx, "SELECT count(*) FROM users").scalar::<i64>().await).await?;
    assert_eq!(depois, usuarios);

    Ok(())
}

// CA3: token inválido, vencido ou usado é recusado.
#[laravel::test]
async fn token_invalido_vencido_ou_usado_e_recusado(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let fila = mail::fake();
    let loja = loja_do_ze().await?;
    let ze = entrar(&app, "proprietario@lancheriadoze.test").await;
    let vendedor = perfil(loja, "vendedor").await?;
    let aceitar = |caminho: String| {
        let app = &app;
        async move {
            app.post(&caminho)
                .form([("nome", "Teste"), ("password", "senha-qualquer")])
                .await
        }
    };

    // Inválido: segredo trocado e loja que não existe.
    let caminho = convidar(&app, &ze, "um@pessoa.test", vendedor, &fila).await;
    let outro_final = if caminho.ends_with('x') { 'y' } else { 'x' };
    let trocado = format!("{}{outro_final}", &caminho[..caminho.len() - 1]);
    aceitar(trocado.clone()).await.assert_invalid(&["convite"]);
    app.get(&trocado)
        .await
        .assert_inertia()
        .equals("convite", json!(null))
        .equals(
            "recusa",
            "Este convite não existe. Confira o link ou peça um convite novo.",
        );
    aceitar("/convites/nao-e-uuid/abc".into())
        .await
        .assert_invalid(&["convite"]);
    assert_eq!(vinculo(loja, "um@pessoa.test").await?, None);

    // Vencido.
    let caminho = convidar(&app, &ze, "dois@pessoa.test", vendedor, &fila).await;
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE convites SET expira_em = now() - interval '1 minute' WHERE email = 'dois@pessoa.test'"
        )
        .update()
        .await
    })
    .await?;
    aceitar(caminho).await.assert_invalid_messages(&[(
        "convite",
        "Este convite venceu. Peça um convite novo a quem convidou você.",
    )]);
    assert_eq!(vinculo(loja, "dois@pessoa.test").await?, None);

    // Usado: o segundo aceite é recusado.
    let caminho = convidar(&app, &ze, "tres@pessoa.test", vendedor, &fila).await;
    aceitar(caminho.clone()).await.assert_redirect_to("/");
    app.post(&caminho)
        .form([("password", "senha-qualquer")])
        .await
        .assert_invalid_messages(&[("convite", "Este convite já foi usado. Entre com a sua conta.")]);

    Ok(())
}

// CA4: Gerente só convida vendedor; vendedor e contador não convidam (403).
#[laravel::test]
async fn gerente_so_convida_vendedor_e_vendedor_e_contador_nao_convidam(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let fila = mail::fake();
    let loja = loja_do_ze().await?;
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;

    convidar(
        &app,
        &gerente,
        "vendedor.novo@pessoa.test",
        perfil(loja, "vendedor").await?,
        &fila,
    )
    .await;
    for chave in ["gerente", "proprietario", "contador"] {
        app.post("/convites")
            .with_cookies_from(&gerente)
            .form([
                ("email", "alguem@pessoa.test".to_string()),
                ("perfil_id", perfil(loja, chave).await?.to_string()),
            ])
            .await
            .assert_forbidden();
    }
    app.get("/usuarios")
        .with_cookies_from(&gerente)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("perfis", 1)
        .equals("perfis.0.chave", "vendedor");

    let contador = entrar(&app, "contador@lancheiro.test").await;
    let contador = app
        .post("/lojas/ativa")
        .with_cookies_from(&contador)
        .form([("loja_id", loja.to_string())])
        .await;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    for sessao in [&vendedor, &contador] {
        app.post("/convites")
            .with_cookies_from(sessao)
            .form([
                ("email", "x@pessoa.test".to_string()),
                ("perfil_id", perfil(loja, "vendedor").await?.to_string()),
            ])
            .await
            .assert_forbidden();
        app.get("/usuarios").with_cookies_from(sessao).await.assert_forbidden();
    }
    fila.assert_queued_times::<ConviteParaLoja>(1);

    Ok(())
}

// Reenvio: link novo (o antigo deixa de valer), no máximo um envio a cada 5 minutos por convite.
#[laravel::test]
async fn reenvio_troca_o_link_e_respeita_a_trava_de_5_minutos(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let fila = mail::fake();
    let loja = loja_do_ze().await?;
    let ze = entrar(&app, "proprietario@lancheriadoze.test").await;
    let antigo = convidar(&app, &ze, "reenvio@pessoa.test", perfil(loja, "gerente").await?, &fila).await;
    let id = em_loja(loja, async |tx| {
        db::query!(tx, "SELECT id FROM convites WHERE email = 'reenvio@pessoa.test'")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("convite gravado");
    let reenvio = format!("/convites/{id}/reenvio");

    // Logo após o convite: travado.
    app.post(&reenvio)
        .with_cookies_from(&ze)
        .await
        .assert_invalid_messages(&[("convite", "Aguarde 5 minutos entre um envio e outro.")]);
    fila.assert_queued_times::<ConviteParaLoja>(1);

    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE convites SET updated_at = now() - interval '6 minutes' WHERE id = {id}"
        )
        .update()
        .await
    })
    .await?;
    app.post(&reenvio)
        .with_cookies_from(&ze)
        .await
        .assert_redirect_to("/usuarios");
    fila.assert_queued_times::<ConviteParaLoja>(2);
    let novo = fila.queued::<ConviteParaLoja>().last().unwrap().mailable().url.clone();
    assert!(!novo.ends_with(&antigo), "link precisa mudar");
    app.get(&antigo).await.assert_inertia().equals("convite", json!(null));

    // Recém-reenviado: travado de novo.
    app.post(&reenvio)
        .with_cookies_from(&ze)
        .await
        .assert_invalid(&["convite"]);

    // Gerente não reenvia convite de gerente.
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    app.post(&reenvio).with_cookies_from(&gerente).await.assert_forbidden();
    fila.assert_queued_times::<ConviteParaLoja>(2);

    Ok(())
}

// Conta com segundo fator: aceitar o convite com a senha não abre a sessão sem o código.
#[laravel::test]
async fn aceite_de_conta_com_segundo_fator_pede_o_codigo(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let fila = mail::fake();
    let loja = loja_do_ze().await?;
    let ze = entrar(&app, "proprietario@lancheriadoze.test").await;
    let email = "proprietario@hamburgueriacentro.test";
    let usuario = na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM users WHERE email = {email}")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("proprietária da hamburgueria") as u64;
    let segredo = app::segundo_fator::gerar_segredo();
    app::segundo_fator::ativar(usuario, &segredo, 0).await?;

    let caminho = convidar(&app, &ze, email, perfil(loja, "gerente").await?, &fila).await;
    let aceite = app.post(&caminho).form([("password", SENHA_DEMONSTRACAO)]).await;
    aceite.assert_redirect_to("/login/codigo");
    assert_eq!(vinculo(loja, email).await?, Some(("gerente".into(), true)));
    app.get("/")
        .with_cookies_from(&aceite)
        .await
        .assert_redirect_to("/login");

    let codigo = app::segundo_fator::codigo_agora(&segredo).expect("código");
    app.post("/login/codigo")
        .with_cookies_from(&aceite)
        .form([("codigo", codigo.as_str())])
        .await
        .assert_redirect_to("/lojas");
    Ok(())
}

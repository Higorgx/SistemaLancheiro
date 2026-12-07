use app;
use laravel::db;
use laravel::model::{create, model};
use laravel::testing::prelude::*;

#[model(table = "sl_tenant_probe")]
struct TenantProbe {
    pub id: i64,
    pub tenant_id: i64,
    pub nome: String,
}

fn erro_e_tenant_ausente(mensagem: &str) -> bool {
    mensagem.contains("unrecognized configuration parameter")
        || mensagem.contains("invalid input syntax for type bigint")
}

fn probe_app() -> Application {
    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            ("FEATURE_STORE", "memory"),
            ("INERTIA_SSR", "false"),
            ("MAIL_MAILER", "log"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            ("SMS_SENDER", "log"),
            ("WORKFLOW_STORE", "memory"),
        ])
        .create()
}

fn probe_app_pool_uma_conexao() -> Application {
    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("DB_MAX_CONNECTIONS", "1"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            ("FEATURE_STORE", "memory"),
            ("INERTIA_SSR", "false"),
            ("MAIL_MAILER", "log"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            ("SMS_SENDER", "log"),
            ("WORKFLOW_STORE", "memory"),
        ])
        .create()
}

#[laravel::test(app = probe_app)]
async fn tenant_1_enxerga_apenas_loja_a_e_nao_insere_tenant_2(_app: Application) -> laravel::Result<()> {
    // Primeira transacao: prova de leitura isolada para tenant 1.
    db::transaction(async |tx| {
        let tenant_id = "1";

        db::query!(tx, "SELECT set_config('app.current_tenant_id', {tenant_id}, true)")
            .statement()
            .await?;

        let linhas = TenantProbe::query().order_by(TenantProbe::id).get().await?;

        assert_eq!(linhas.len(), 1, "tenant 1 deve enxergar exatamente uma linha");
        assert_eq!(linhas[0].tenant_id, 1, "tenant 1 so pode ler o proprio tenant");
        assert_eq!(linhas[0].nome, "loja-a", "tenant 1 deve enxergar apenas a loja-a");

        Ok(())
    })
    .await?;

    // Segunda transacao: tentativa de escrita cruzada deve falhar com RLS.
    let erro = db::transaction(async |tx| {
        let tenant_id = "1";

        db::query!(tx, "SELECT set_config('app.current_tenant_id', {tenant_id}, true)")
            .statement()
            .await?;

        create!(TenantProbe {
            tenant_id: 2,
            nome: "tentativa-tenant-2",
        })
        .await?;

        Ok::<(), laravel::Error>(())
    })
    .await
    .expect_err("insert com tenant_id=2 dentro do contexto do tenant 1 deve falhar");

    let mensagem = erro.to_string();
    assert!(
        mensagem.contains("row-level security") || mensagem.contains("RLS"),
        "erro esperado de RLS. mensagem recebida: {mensagem}"
    );

    Ok(())
}

#[laravel::test(app = probe_app)]
async fn consulta_sem_set_config_falha_dentro_da_transacao(_app: Application) -> laravel::Result<()> {
    let erro = db::transaction(async |_tx| {
        let _ = TenantProbe::query().order_by(TenantProbe::id).get().await?;

        Ok::<(), laravel::Error>(())
    })
    .await
    .expect_err("consulta sem tenant deve falhar");

    let mensagem = erro.to_string();
    assert!(
        erro_e_tenant_ausente(&mensagem),
        "erro esperado de tenant ausente. mensagem recebida: {mensagem}"
    );

    Ok(())
}

#[laravel::test(app = probe_app_pool_uma_conexao)]
async fn tenant_nao_e_herdado_entre_transacoes_na_mesma_conexao_de_pool(_app: Application) -> laravel::Result<()> {
    db::transaction(async |tx| {
        let tenant_id = "1";

        db::query!(tx, "SELECT set_config('app.current_tenant_id', {tenant_id}, true)")
            .statement()
            .await?;

        let linhas = TenantProbe::query().order_by(TenantProbe::id).get().await?;
        assert_eq!(linhas.len(), 1, "tenant 1 deve enxergar exatamente uma linha");
        assert_eq!(linhas[0].nome, "loja-a", "tenant 1 deve enxergar apenas a loja-a");

        Ok(())
    })
    .await?;

    let erro = db::transaction(async |_tx| {
        let _ = TenantProbe::query().order_by(TenantProbe::id).get().await?;

        Ok::<(), laravel::Error>(())
    })
    .await
    .expect_err("tenant nao pode permanecer definido apos commit da transacao anterior");

    let mensagem = erro.to_string();
    assert!(
        erro_e_tenant_ausente(&mensagem),
        "erro esperado de tenant ausente na segunda transacao. mensagem recebida: {mensagem}"
    );

    Ok(())
}

#[laravel::test(app = probe_app)]
async fn framework_aceita_duas_conexoes_com_papeis_distintos(_app: Application) -> laravel::Result<()> {
    let usuario_loja = db::query!("SELECT current_user")
        .scalar::<String>()
        .await?
        .expect("consulta deve retornar current_user na conexao default");

    let conexao_plataforma = db::connection("platform")?;
    let usuario_plataforma = db::query!(conexao_plataforma, "SELECT current_user")
        .scalar::<String>()
        .await?
        .expect("consulta deve retornar current_user na conexao platform");

    assert_eq!(usuario_loja, "sl_app_probe", "conexao default deve usar o papel de loja");
    assert_eq!(
        usuario_plataforma, "sl_platform_probe",
        "conexao platform deve usar o papel de plataforma"
    );

    Ok(())
}

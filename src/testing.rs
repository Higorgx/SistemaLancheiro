use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests, reading `.env.testing` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    // Sem `.env.testing`, o framework leria o `.env` de desenvolvimento, com credenciais reais.
    let raiz = env!("CARGO_MANIFEST_DIR");
    assert!(
        std::path::Path::new(raiz).join(".env.testing").is_file(),
        "crie o .env.testing (copie o .env.example e aponte para o banco de testes); os testes nunca leem o .env"
    );
    crate::configure()
        .for_testing(raiz)
        .with_envs([
            // Nenhum serviço externo real nos testes (e-mail, Pix, fiscal, WhatsApp).
            (crate::email::LIGA_ENVIO_REAL, ""),
            ("RESEND_API_KEY", ""),
            ("MAIL_HOST", "localhost"),
            ("MAIL_USERNAME", ""),
            ("MAIL_PASSWORD", ""),
            ("FISCAL_PROVEDOR", "falso"),
            ("PAGAMENTO_PROVEDOR", "falso"),
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            ("FEATURE_STORE", "memory"),
            ("INERTIA_SSR", "false"),
            ("MAIL_MAILER", "log"),
            ("OTEL_SDK_DISABLED", "true"),
            // Sem conexão de plataforma: os testes assumem o papel na conexão padrão (D-13).
            ("PLATFORM_DATABASE_URL", ""),
            ("QUEUE_CONNECTION", "sync"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            ("SMS_SENDER", "log"),
            ("WORKFLOW_STORE", "memory"),
        ])
        .refresh_database()
}

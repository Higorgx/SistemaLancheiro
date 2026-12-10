use std::sync::{Condvar, Mutex, PoisonError};
use std::time::Duration;

use laravel::Application;
use laravel::container::{Container, Registrar};
use laravel::foundation::{ApplicationBuilder, ServiceProvider};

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
            ("WHATSAPP_PROVEDOR", "falso"),
            ("COBRANCA_PROVEDOR", "falso"),
            ("COBRANCA_WEBHOOK_TOKEN", "token-de-teste-do-webhook-de-cobranca"),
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
        .with_providers(|providers| {
            providers.add(UmBancoPorVez);
        })
}

// Depois de cada recompilação, todos os bancos de teste se reconstroem. Em paralelo, os `DROP TABLE`
// de dezenas de tabelas esgotam a tabela de locks do PostgreSQL ("out of shared memory"). A vez é
// pega no registro (antes de qualquer boot) e solta no boot deste provider, que roda depois do
// provider do banco: o preparo do banco fica em fila; o resto do teste continua em paralelo.
static OCUPADO: Mutex<bool> = Mutex::new(false);
static LIVRE: Condvar = Condvar::new();

struct VezDoBanco(Mutex<bool>);

impl VezDoBanco {
    fn pegar() -> Self {
        let ocupado = OCUPADO.lock().unwrap_or_else(PoisonError::into_inner);
        // ponytail: espera limitada, para um app criado e nunca iniciado não travar os outros.
        let (mut ocupado, _) = LIVRE
            .wait_timeout_while(ocupado, Duration::from_secs(120), |ocupado| *ocupado)
            .unwrap_or_else(PoisonError::into_inner);
        *ocupado = true;
        Self(Mutex::new(true))
    }

    fn soltar(&self) {
        if std::mem::take(&mut *self.0.lock().unwrap_or_else(PoisonError::into_inner)) {
            *OCUPADO.lock().unwrap_or_else(PoisonError::into_inner) = false;
            LIVRE.notify_one();
        }
    }
}

impl Drop for VezDoBanco {
    fn drop(&mut self) {
        self.soltar();
    }
}

struct UmBancoPorVez;

impl ServiceProvider for UmBancoPorVez {
    fn register(&self, app: &mut Registrar) {
        app.instance(VezDoBanco::pegar());
    }

    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        app.resolve::<VezDoBanco>().await?.soltar();
        Ok(())
    }
}

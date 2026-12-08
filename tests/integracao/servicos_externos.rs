// Nenhum teste usa serviço externo real (e-mail, Pix, fiscal, WhatsApp) nem lê credencial do `.env`
// de desenvolvimento. Os testes Rust leem só o `.env.testing`, com as travas de `src/testing.rs`; os
// de navegador sobem o servidor por `scripts/servidor-e2e.sh`. Integração nova (Pix automático,
// NFC-e, WhatsApp) entra nas listas daqui junto com a primeira linha de código dela.

use app::config::services::Provedores;
use app::email::{ChaveResend, Smtp};
use laravel::config::mail::MailerConfig;
use laravel::testing::prelude::*;

const CREDENCIAIS_EXTERNAS: [&str; 10] = [
    "LANCHEIRO_EMAIL_REAL",
    "RESEND_API_KEY",
    "MAIL_USERNAME",
    "MAIL_PASSWORD",
    "AWS_ACCESS_KEY_ID",
    "AWS_SECRET_ACCESS_KEY",
    "TELNYX_KEY",
    "SLACK_BOT_TOKEN",
    "SLACK_SIGNING_SECRET",
    "SENTRY_DSN",
];
const PREFIXOS_EXTERNOS: [&str; 4] = ["PIX_", "NFCE_", "FISCAL_", "WHATSAPP_"];

fn conferir_sem_servico_externo() {
    let config = laravel::config();
    let reais: Vec<_> = config
        .mail
        .mailers
        .iter()
        .filter(|(_, mailer)| !matches!(mailer, MailerConfig::Log | MailerConfig::Failover(_)))
        .map(|(nome, _)| nome.clone())
        .collect();
    assert_eq!(reais, Vec::<String>::new(), "todo mailer escreve no log nos testes");
    assert_eq!(config.section::<ChaveResend>().chave, "");
    let smtp = config.section::<Smtp>();
    assert_eq!((smtp.usuario.as_str(), smtp.senha.as_str()), ("", ""));
    let provedores = config.section::<Provedores>();
    assert_eq!(
        (provedores.fiscal.as_str(), provedores.pagamento.as_str()),
        ("falso", "falso")
    );
}

#[laravel::test]
async fn testes_nao_usam_servico_externo_real(_app: Application) -> laravel::Result<()> {
    conferir_sem_servico_externo();
    Ok(())
}

/// O `.env` de desenvolvimento com o envio real ligado e provedores reais pedidos.
fn app_com_tudo_real_pedido() -> Application {
    app::testing::configure()
        .with_envs([
            ("MAIL_MAILER", "resend"),
            ("LANCHEIRO_EMAIL_REAL", "sim"),
            ("RESEND_API_KEY", "re_chave_de_desenvolvimento"),
            ("MAIL_PASSWORD", "senha-de-desenvolvimento"),
        ])
        .create()
}

// Mesmo pedindo envio real, o ambiente de testes não envia: todo mailer continua no log.
#[laravel::test(app = app_com_tudo_real_pedido)]
async fn envio_real_pedido_continua_no_log(_app: Application) -> laravel::Result<()> {
    let reais: Vec<_> = laravel::config()
        .mail
        .mailers
        .iter()
        .filter(|(_, mailer)| !matches!(mailer, MailerConfig::Log | MailerConfig::Failover(_)))
        .map(|(nome, _)| nome.clone())
        .collect();
    assert_eq!(reais, Vec::<String>::new());
    Ok(())
}

fn valores(arquivo: &str) -> Vec<(String, String)> {
    std::fs::read_to_string(arquivo)
        .unwrap_or_else(|erro| panic!("{arquivo}: {erro}"))
        .lines()
        .filter_map(|linha| linha.split_once('='))
        .filter(|(chave, _)| !chave.trim_start().starts_with('#'))
        .map(|(chave, valor)| (chave.trim().to_string(), valor.trim().trim_matches('"').to_string()))
        .collect()
}

fn externa(chave: &str) -> bool {
    CREDENCIAIS_EXTERNAS.contains(&chave) || PREFIXOS_EXTERNOS.iter().any(|prefixo| chave.starts_with(prefixo))
}

// O `.env.testing` não guarda credencial de serviço externo.
#[test]
fn env_de_testes_sem_credencial_externa() {
    let preenchidas: Vec<_> = valores(concat!(env!("CARGO_MANIFEST_DIR"), "/.env.testing"))
        .into_iter()
        .filter(|(chave, valor)| externa(chave) && !valor.is_empty())
        .map(|(chave, _)| chave)
        .collect();
    assert_eq!(preenchidas, Vec::<String>::new());
}

// O servidor dos testes de navegador apaga as credenciais do `.env` e força log e provedores falsos.
#[test]
fn servidor_dos_testes_de_navegador_sem_servico_externo() {
    let script = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/scripts/servidor-e2e.sh")).unwrap();
    let antes_de_subir = script.split("exec ").next().unwrap();
    for trava in [
        "unset LANCHEIRO_EMAIL_REAL RESEND_API_KEY MAIL_USERNAME MAIL_PASSWORD MAIL_HOST",
        "MAIL_MAILER=log",
        "FISCAL_PROVEDOR=falso PAGAMENTO_PROVEDOR=falso",
    ] {
        assert!(antes_de_subir.contains(trava), "falta no servidor-e2e.sh: {trava}");
    }
    assert!(
        antes_de_subir.rfind(". ./.env").unwrap() < antes_de_subir.find("unset LANCHEIRO_EMAIL_REAL").unwrap(),
        "as travas vêm depois de ler o .env"
    );
}

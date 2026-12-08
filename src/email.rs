//! E-mail (PU-015). Por padrão nada sai da máquina: todo mailer escreve no log. O envio real só
//! liga com `LANCHEIRO_EMAIL_REAL=sim`, e nunca no ambiente de testes. Mesmo ligado, destinatário
//! de exemplo (domínios reservados, como os `.test` do seeder) não recebe e-mail real.
//!
//! Transportes reais: `resend` (API do Resend, `RESEND_API_KEY`) e `smtp` (STARTTLS, `MAIL_HOST`,
//! `MAIL_PORT`, `MAIL_USERNAME`, `MAIL_PASSWORD`). Escolha com `MAIL_MAILER`.

use laravel::config::Section;
use laravel::config::mail::{Mail, MailerConfig};
use laravel::mail::{Address, Email, SentMessage, Transport};
use lettre::address::Envelope;
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Tokio1Executor};
use serde_json::json;

/// Variável que liga o envio real.
pub const LIGA_ENVIO_REAL: &str = "LANCHEIRO_EMAIL_REAL";

/// Domínios que nunca recebem e-mail real (RFC 2606 e RFC 6761).
fn de_exemplo(endereco: &str) -> bool {
    let dominio = endereco.rsplit('@').next().unwrap_or_default().to_ascii_lowercase();
    [".test", ".example", ".invalid", ".localhost"]
        .iter()
        .any(|final_reservado| dominio.ends_with(final_reservado))
        || ["example.com", "example.net", "example.org"]
            .iter()
            .any(|reservado| dominio == *reservado || dominio.ends_with(&format!(".{reservado}")))
}

fn reais(enderecos: &[Address]) -> Vec<String> {
    enderecos
        .iter()
        .filter(|endereco| !de_exemplo(endereco.email()))
        .map(ToString::to_string)
        .collect()
}

/// Destinatários reais de para, cópia e cópia oculta; `None` se todos são de exemplo.
fn destinatarios_reais(email: &Email) -> Option<(Vec<String>, Vec<String>, Vec<String>)> {
    let (para, copia, oculta) = (reais(email.to()), reais(email.cc()), reais(email.bcc()));
    if para.is_empty() && copia.is_empty() && oculta.is_empty() {
        tracing::info!(
            id = email.id(),
            assunto = email.subject(),
            "e-mail só para destinatários de exemplo: não enviado"
        );
        return None;
    }
    Some((para, copia, oculta))
}

/// Sem envio real, todo mailer vira log; com ele, `resend` e `smtp` passam pelos transportes
/// daqui, que descartam destinatário de exemplo, e os demais continuam no log.
pub fn configurar(mail: &mut Mail, envio_real: bool) {
    let nomes: Vec<String> = mail
        .mailers
        .iter()
        .filter(|(_, mailer)| !matches!(mailer, MailerConfig::Log | MailerConfig::Failover(_)))
        .map(|(nome, _)| nome.clone())
        .chain(["resend".to_string(), "smtp".to_string()])
        .collect();
    for nome in nomes {
        let mailer = match nome.as_str() {
            "resend" if envio_real => MailerConfig::custom("resend_real").into(),
            "smtp" if envio_real => MailerConfig::custom("smtp_real").into(),
            _ => MailerConfig::Log,
        };
        mail.add_mailer(nome, mailer);
    }
}

/// O envio real está ligado? Nunca no ambiente de testes.
pub fn envio_real(liga: Option<&str>, ambiente: Option<&str>) -> bool {
    liga == Some("sim") && ambiente != Some("testing")
}

/// Servidor e conta. A senha fica só no `.env`, que não vai para o repositório.
#[derive(Debug, Clone, Section)]
pub struct Smtp {
    #[env("MAIL_HOST", default = "localhost")]
    pub host: String,
    #[env("MAIL_PORT", default = 587)]
    pub porta: u16,
    #[env("MAIL_USERNAME", default = "")]
    pub usuario: String,
    #[env("MAIL_PASSWORD", default = "")]
    pub senha: String,
}

pub struct SmtpTransport {
    cliente: AsyncSmtpTransport<Tokio1Executor>,
}

impl SmtpTransport {
    pub fn new(config: &Smtp) -> laravel::Result<Self> {
        let cliente = AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&config.host)?
            .port(config.porta)
            .credentials(Credentials::new(config.usuario.clone(), config.senha.clone()))
            .build();
        Ok(Self { cliente })
    }
}

impl Transport for SmtpTransport {
    async fn send(&self, email: &Email) -> laravel::Result<SentMessage> {
        let Some((para, copia, oculta)) = destinatarios_reais(email) else {
            return Ok(SentMessage::new(email.id()));
        };
        let destinos = para
            .iter()
            .chain(&copia)
            .chain(&oculta)
            .map(|destino| destino.parse())
            .collect::<Result<Vec<lettre::Address>, _>>()?;
        let envelope = Envelope::new(Some(email.from().email().parse()?), destinos)?;
        self.cliente.send_raw(&envelope, &email.to_mime().await?).await?;
        Ok(SentMessage::new(email.id()))
    }
}

#[derive(Debug, Clone, Section)]
pub struct ChaveResend {
    #[env("RESEND_API_KEY", default = "")]
    pub chave: String,
}

/// Envio pela API do Resend, só para os destinatários reais.
pub struct ResendTransport {
    chave: String,
    http: reqwest::Client,
}

impl ResendTransport {
    pub fn new(config: &ChaveResend) -> Self {
        // ring já está na árvore de dependências (D-15), como no agente de impressão.
        #[allow(deprecated)]
        let _ = rustls::crypto::ring::default_provider().install_default();
        Self {
            chave: config.chave.clone(),
            http: reqwest::Client::new(),
        }
    }
}

impl Transport for ResendTransport {
    async fn send(&self, email: &Email) -> laravel::Result<SentMessage> {
        let Some((para, copia, oculta)) = destinatarios_reais(email) else {
            return Ok(SentMessage::new(email.id()));
        };
        if self.chave.is_empty() {
            return Err(laravel::Error::msg("RESEND_API_KEY vazia"));
        }
        let corpo = json!({
            "from": email.from().to_string(),
            "to": para,
            "cc": copia,
            "bcc": oculta,
            "subject": email.subject(),
            "html": email.html(),
            "text": email.text(),
        });
        let resposta = self
            .http
            .post("https://api.resend.com/emails")
            .bearer_auth(&self.chave)
            .header("Idempotency-Key", email.id())
            .json(&corpo)
            .send()
            .await
            .map_err(|erro| laravel::Error::msg(format!("Resend fora do ar: {erro}")))?;
        if !resposta.status().is_success() {
            let status = resposta.status();
            let texto = resposta.text().await.unwrap_or_default();
            return Err(laravel::Error::msg(format!("Resend recusou ({status}): {texto}")));
        }
        Ok(SentMessage::new(email.id()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usuarios_de_exemplo_nunca_recebem() {
        for endereco in [
            "proprietario@lancheriadoze.test",
            "contador@lancheiro.test",
            "alguem@example.com",
            "x@sub.example.org",
            "y@loja.invalid",
        ] {
            assert!(de_exemplo(endereco), "{endereco}");
        }
        for endereco in ["dono@gmail.com", "x@exemplo.com.br", "y@testes.com"] {
            assert!(!de_exemplo(endereco), "{endereco}");
        }
    }

    #[test]
    fn sem_a_variavel_tudo_vai_para_o_log() {
        assert!(!envio_real(None, Some("local")));
        assert!(!envio_real(Some("1"), Some("local")));
        assert!(!envio_real(Some("sim"), Some("testing")));
        assert!(envio_real(Some("sim"), Some("local")));

        let mut mail = Mail::default();
        mail.default = "resend".into();
        configurar(&mut mail, false);
        assert!(
            mail.mailers
                .iter()
                .all(|(_, mailer)| matches!(mailer, MailerConfig::Log | MailerConfig::Failover(_))),
            "{:?}",
            mail.mailers
        );

        let mut mail = Mail::default();
        configurar(&mut mail, true);
        assert!(matches!(mail.mailers["resend"], MailerConfig::Custom(_)));
        assert!(matches!(mail.mailers["smtp"], MailerConfig::Custom(_)));
        assert!(matches!(mail.mailers["ses"], MailerConfig::Log));
    }
}

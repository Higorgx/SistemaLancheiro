//! Envio de e-mail por SMTP (PU-015). O framework traz só Resend, SES e log; este transporte entrega
//! por SMTP com STARTTLS o MIME que o framework já monta. Selecione com `MAIL_MAILER=smtp`.

use laravel::config::Section;
use laravel::mail::{Email, SentMessage, Transport};
use lettre::address::Envelope;
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Tokio1Executor};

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
        let destinos = email
            .to()
            .iter()
            .chain(email.cc())
            .chain(email.bcc())
            .map(|destino| destino.email().parse())
            .collect::<Result<Vec<lettre::Address>, _>>()?;
        let envelope = Envelope::new(Some(email.from().email().parse()?), destinos)?;
        self.cliente.send_raw(&envelope, &email.to_mime().await?).await?;
        Ok(SentMessage::new(email.id()))
    }
}

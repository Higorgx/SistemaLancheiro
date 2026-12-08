use laravel::console::{Console, command};
use laravel::mail::{self, Message};

/// Envia agora um e-mail de teste pelo mailer configurado, para conferir o SMTP.
#[command("email:teste")]
async fn email_teste(
    /// Endereço que recebe o teste.
    para: String,
    console: &mut Console,
) -> laravel::Result<()> {
    mail::to(para.as_str())
        .send(
            Message::new()
                .subject("Lancheiro: teste de e-mail")
                .text("Se você recebeu esta mensagem, o envio de e-mail do Lancheiro está funcionando."),
        )
        .await?;
    console.line(format!("E-mail de teste enviado para {para}."));
    Ok(())
}

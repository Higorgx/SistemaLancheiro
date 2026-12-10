//! Esqueci minha senha: o link chega por e-mail. Quem ligou o segundo fator troca também pelo código
//! do aplicativo (`senhas_pelo_segundo_fator`); sem e-mail nem aplicativo, fala com o suporte.

use laravel::auth::Passwords;
use laravel::inertia::{self, Page};
use laravel::mail;
use laravel::prelude::*;

use crate::http::handlers::senhas_redefinidas;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct PedidoDeLink {
    #[validate(required.message("Informe o e-mail."), email.message("Confira o e-mail."))]
    email: String,
}

#[derive(laravel::mail::Mailable)]
#[mail(subject = "Troque sua senha do Lancheiro")]
pub struct RedefinirSenha {
    pub nome: String,
    pub url: String,
}

pub async fn create() -> Page {
    inertia::render("Auth/EsqueciASenha", ())
}

/// A resposta é a mesma com ou sem conta: a tela não conta quem tem cadastro.
pub async fn store(passwords: Passwords<User>, Valid(pedido): Valid<PedidoDeLink>) -> laravel::Result<Redirect> {
    let email = pedido.email.trim().to_string();
    passwords
        .send_reset_link_with(&email, async |usuario, token| {
            let url = route!(senhas_redefinidas::show, token = &token, email = &email)?;
            mail::to(&usuario.email)
                .queue(RedefinirSenha {
                    nome: usuario.name.clone(),
                    url,
                })
                .await
        })
        .await?;
    inertia::flash(
        "aviso",
        "Se o e-mail tiver conta, mandamos um link para trocar a senha. Ele vale por 60 minutos.",
    )?;
    Ok(Redirect::back())
}

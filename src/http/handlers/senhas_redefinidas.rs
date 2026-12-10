//! Nova senha pelo link do e-mail. O link vale 60 minutos e uma vez só; trocar a senha tira a conta
//! de todos os aparelhos.

use laravel::auth::Passwords;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::handlers::sessions;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct NovaSenha {
    #[validate(required)]
    token: String,
    #[validate(required, email)]
    email: String,
    #[validate(
        required.message("Informe a nova senha."),
        password,
        confirmed.message("A confirmação não confere com a senha.")
    )]
    password: Password,
}

#[laravel::query]
pub struct Link {
    #[default]
    email: String,
}

#[laravel::auth::page(reset_password)]
pub async fn show(
    passwords: Passwords<User>,
    Params(token): Params<String>,
    Query(Link { email }): Query<Link>,
) -> laravel::Result<Page> {
    let valido = passwords.validate(&email, &token).await?.is_some();
    Ok(inertia::render(
        "Auth/RedefinirSenha",
        props! { "token" => token, "email" => email, "valido" => valido },
    ))
}

pub async fn store(passwords: Passwords<User>, Valid(nova): Valid<NovaSenha>) -> laravel::Result<Redirect> {
    passwords.reset(&nova.email, &nova.token, &nova.password).await?;
    inertia::flash("aviso", "Senha trocada. Entre com a nova senha.")?;
    Ok(redirect!(sessions::create))
}

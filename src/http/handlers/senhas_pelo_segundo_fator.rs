//! Trocar a senha esquecida com o código do aplicativo, para quem ligou o segundo fator. Sem o
//! aplicativo, vale o link por e-mail.

use laravel::db;
use laravel::hash::{self, Password};
use laravel::inertia;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::invalid;

use crate::http::handlers::sessions;
use crate::segundo_fator;
use crate::tenant::na_plataforma;

#[laravel::input]
#[validate(anyone)]
pub struct TrocaPeloCodigo {
    #[validate(required.message("Informe o e-mail."), email.message("Confira o e-mail."))]
    email: String,
    #[validate(required.message("Informe o código do aplicativo."))]
    codigo: String,
    #[validate(
        required.message("Informe a nova senha."),
        password,
        confirmed.message("A confirmação não confere com a senha.")
    )]
    password: Password,
}

/// Código de 6 dígitos sem a senha: o teto por e-mail é curto e vale também por hora.
const LIMITES: [(&str, Limit); 2] = [("minuto", Limit::per_minute(5)), ("hora", Limit::per_hour(15))];

pub async fn store(Valid(troca): Valid<TrocaPeloCodigo>) -> laravel::Result<Redirect> {
    let email = troca.email.trim().to_lowercase();
    for (janela, limite) in LIMITES {
        rate_limit::check(&format!("senha-pelo-codigo:{janela}:{email}"), limite).await??;
    }
    let usuario = na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM users WHERE lower(email) = {email} AND NOT tecnico")
            .scalar::<i64>()
            .await
    })
    .await?;
    let mut conferido = None;
    if let Some(id) = usuario
        && let Some((segredo, ultimo)) = segundo_fator::do_usuario(id as u64).await?
    {
        conferido = segundo_fator::conferir(&segredo, &troca.codigo, ultimo).map(|passo| (id, passo));
    }
    let Some((id, passo)) = conferido else {
        for (janela, limite) in LIMITES {
            rate_limit::hit(&format!("senha-pelo-codigo:{janela}:{email}"), limite).await?;
        }
        invalid!(codigo => "E-mail ou código errado. Sem o aplicativo, peça o link por e-mail.");
    };
    segundo_fator::registrar_passo(id as u64, passo).await?;
    let senha = hash::make(&troca.password).await?;
    na_plataforma(async |tx| {
        db::query!(
            tx,
            "UPDATE users SET password = {senha}, updated_at = now() WHERE id = {id}"
        )
        .update()
        .await
    })
    .await?;
    inertia::flash("aviso", "Senha trocada. Entre com a nova senha.")?;
    Ok(redirect!(sessions::create))
}

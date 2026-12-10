//! Equipe da plataforma (H150): só o dono da plataforma inclui, troca papel e desativa.

use laravel::auth::Authenticated;
use laravel::http::Request;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};

use crate::models::User;
use crate::plataforma::{self, Papel};

async fn so_o_dono(request: &Request) -> laravel::Result<bool> {
    let usuario = request.user::<User>().await?.ok_or_else(|| laravel::abort(401))?;
    plataforma::exigir(usuario.id, &[Papel::Dono]).await?;
    Ok(true)
}

#[laravel::input]
pub struct NovaPessoa {
    #[validate(required.message("Informe o e-mail da conta."), max_length(160))]
    email: String,
    #[validate(required, one_of("dono", "financeiro", "suporte").message("Escolha dono da plataforma, financeiro ou suporte."))]
    papel: String,
    #[validate(required.message("Diga o motivo."), max_length(300))]
    motivo: String,
}

impl ValidatesRequest for NovaPessoa {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        so_o_dono(request).await
    }
}

#[laravel::input]
pub struct Acesso {
    #[validate(required, one_of("dono", "financeiro", "suporte").message("Escolha dono da plataforma, financeiro ou suporte."))]
    papel: String,
    ativo: bool,
    #[validate(required.message("Diga o motivo."), max_length(300))]
    motivo: String,
}

impl ValidatesRequest for Acesso {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        so_o_dono(request).await
    }
}

pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    plataforma::exigir(usuario.id, &[Papel::Dono]).await?;
    let equipe = plataforma::equipe().await?;
    Ok(inertia::render(
        "Plataforma/Equipe",
        props! { equipe, eu => usuario.id },
    ))
}

pub async fn store(usuario: Authenticated<User>, Valid(dados): Valid<NovaPessoa>) -> laravel::Result<Redirect> {
    let papel = Papel::da_chave(&dados.papel).ok_or_else(|| laravel::abort(422))?;
    if let Err(motivo) = plataforma::incluir(usuario.id, &dados.email, papel, &dados.motivo).await? {
        invalid!(email => motivo);
    }
    inertia::flash("aviso", "Pessoa incluída na equipe.")?;
    Ok(redirect!(index))
}

pub async fn update(
    usuario: Authenticated<User>,
    Params(pessoa): Params<i64>,
    Valid(dados): Valid<Acesso>,
) -> laravel::Result<Redirect> {
    let papel = Papel::da_chave(&dados.papel).ok_or_else(|| laravel::abort(422))?;
    if let Err(motivo) = plataforma::alterar(usuario.id, pessoa, papel, dados.ativo, &dados.motivo).await? {
        invalid!(papel => motivo);
    }
    inertia::flash("aviso", "Acesso alterado.")?;
    Ok(redirect!(index))
}

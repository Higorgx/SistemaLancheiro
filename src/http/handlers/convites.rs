//! Envio de convite (H20 CA1, CA4).

use laravel::auth::Authenticated;
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};

use crate::acesso::{autorizar, loja_ativa, perfil_na_loja};
use crate::convites::{self, perfil_da_loja};
use crate::http::handlers::usuarios;
use crate::models::{Loja, User};
use crate::permissoes::Permissao;
use crate::plataforma::funcionalidades::vaga_para_pessoa;
use crate::tenant::na_plataforma;

#[laravel::input]
pub struct NovoConvite {
    #[transform(lowercase)]
    #[validate(
        required.message("Informe o e-mail."),
        email.message("Informe um e-mail válido."),
        max_length(255).message("Use no máximo 255 caracteres.")
    )]
    email: String,
    #[validate(required.message("Escolha o perfil."))]
    perfil_id: i64,
}

// Quem não gerencia nem vendedores recebe 403 antes de qualquer validação.
impl ValidatesRequest for NovoConvite {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::VendedoresGerenciar).await
    }
}

pub async fn store(usuario: Authenticated<User>, Valid(novo): Valid<NovoConvite>) -> laravel::Result<Redirect> {
    let loja_id = loja_ativa()?;
    let Some(perfil) = perfil_da_loja(loja_id, novo.perfil_id).await? else {
        invalid!(perfil_id => "Escolha um perfil desta loja.");
    };
    let permissoes = perfil_na_loja(loja_id, usuario.id as i64)
        .await?
        .map(|perfil| perfil.permissoes())
        .unwrap_or_default();
    if !usuarios::pode_convidar_para(&permissoes, &perfil) {
        return Err(laravel::abort(403));
    }
    if let Some(motivo) = vaga_para_pessoa(loja_id).await? {
        invalid!(email => motivo);
    }

    let loja = na_plataforma(async |_| Loja::find(loja_id).await)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    convites::convidar(&loja, &perfil, &novo.email, usuario.id as i64).await?;

    inertia::flash("aviso", format!("Convite enviado para {}.", novo.email))?;
    Ok(redirect!(usuarios::index))
}

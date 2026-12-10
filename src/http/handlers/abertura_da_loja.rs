//! Modo de abertura da loja (H180 CA1): automática pelos horários ou manual pelo botão. Só quem
//! mexe na configuração da loja escolhe.

use laravel::db;
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;

use crate::acesso::{autorizar, loja_ativa};
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[laravel::input]
pub struct ModoDeAbertura {
    #[validate(required, one_of("automatica", "manual").message("Escolha automática ou manual."))]
    modo: String,
}

impl ValidatesRequest for ModoDeAbertura {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::Configuracao).await
    }
}

pub async fn update(Valid(dados): Valid<ModoDeAbertura>) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    let modo = dados.modo;
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE configuracoes_loja SET abertura = {modo}, updated_at = now()"
        )
        .update()
        .await
    })
    .await?;
    let aviso = if modo == "manual" {
        "Abertura manual: a loja abre e fecha pelo botão."
    } else {
        "Abertura automática: a loja segue os horários."
    };
    inertia::flash("aviso", aviso)?;
    Ok(Redirect::back())
}

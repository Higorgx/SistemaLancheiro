//! Publicação do cardápio digital pela loja (H64, RF-15 CA1): Proprietário e Gerente publicam e
//! tiram do ar; o link usa o identificador público da loja e o QR aponta para ele.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Request;
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;
use serde_json::json;

use crate::acesso::{autorizar, exigir, loja_ativa};
use crate::models::{Loja, User};
use crate::permissoes::Permissao;
use crate::tenant::{em_loja, na_plataforma};

#[laravel::input]
pub struct Publicacao {
    publicado: bool,
}

impl ValidatesRequest for Publicacao {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::ProdutosEditar).await
    }
}

pub async fn edit(usuario: Authenticated<User>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::ProdutosEditar).await?;
    let loja = loja_ativa()?;
    let public_id = na_plataforma(async |_| Loja::find(loja).await)
        .await?
        .ok_or_else(|| laravel::abort(404))?
        .public_id;
    let publicado = em_loja(loja, async |tx| {
        db::query!(tx, "SELECT cardapio_publicado FROM configuracoes_loja")
            .scalar::<bool>()
            .await
    })
    .await?
    .unwrap_or(false);
    let link = format!(
        "{}/cardapio/{public_id}",
        laravel::config().app.url.trim_end_matches('/')
    );
    Ok(inertia::render(
        "CardapioDigital/Edit",
        json!({ "publicado": publicado, "link": link }),
    ))
}

pub async fn update(Valid(dados): Valid<Publicacao>) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    let publicado = dados.publicado;
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE configuracoes_loja SET cardapio_publicado = {publicado}, updated_at = now()"
        )
        .update()
        .await
    })
    .await?;
    inertia::flash(
        "aviso",
        if publicado {
            "Cardápio publicado."
        } else {
            "Cardápio fora do ar."
        },
    )?;
    Ok(redirect!(edit))
}

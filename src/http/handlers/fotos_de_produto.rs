//! Foto do produto, que o cliente vê no cardápio digital. Mandar de novo troca a foto.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::{Request, UploadedFile};
use laravel::inertia;
use laravel::prelude::*;
use laravel::storage;
use laravel::validation::ValidatesRequest;

use crate::acesso::{autorizar, exigir, loja_ativa};
use crate::http::handlers::produtos;
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[laravel::input]
pub struct FotoDoProduto {
    #[validate(
        required.message("Escolha a foto."),
        image.message("Use uma foto JPG, PNG ou WebP."),
        max_kilobytes(4096).message("A foto pode ter até 4 MB.")
    )]
    foto: UploadedFile,
}

impl ValidatesRequest for FotoDoProduto {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::ProdutosEditar).await
    }
}

/// Grava a foto nova e devolve o caminho da antiga, para apagar o arquivo; 404 se o produto não é da loja.
async fn trocar(loja: i64, produto: i64, nova: Option<String>) -> laravel::Result<Option<String>> {
    let antiga = em_loja(loja, async |tx| {
        let linhas = db::query!(tx, "SELECT foto FROM produtos WHERE id = {produto} FOR UPDATE")
            .select()
            .await?;
        let Some(linha) = linhas.first() else {
            return Ok(None);
        };
        let antiga: Option<String> = linha.try_get("foto")?;
        db::query!(
            tx,
            "UPDATE produtos SET foto = {nova}, updated_at = now() WHERE id = {produto}"
        )
        .update()
        .await?;
        Ok(Some(antiga))
    })
    .await?;
    match antiga {
        Some(antiga) => Ok(antiga),
        None => laravel::abort!(404),
    }
}

pub async fn store(Params(produto): Params<i64>, Valid(dados): Valid<FotoDoProduto>) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    let caminho = dados.foto.store(format!("produtos/{loja}")).disk("public").await?;
    let antiga = match trocar(loja, produto, Some(caminho.clone())).await {
        Ok(antiga) => antiga,
        Err(erro) => {
            storage::disk("public")?.delete(&caminho).await?;
            return Err(erro);
        }
    };
    if let Some(antiga) = antiga {
        storage::disk("public")?.delete(&antiga).await?;
    }
    inertia::flash("aviso", "Foto salva.")?;
    Ok(redirect!(produtos::edit, produto))
}

pub async fn destroy(usuario: Authenticated<User>, Params(produto): Params<i64>) -> laravel::Result<Redirect> {
    exigir(usuario.id, Permissao::ProdutosEditar).await?;
    let loja = loja_ativa()?;
    if let Some(antiga) = trocar(loja, produto, None).await? {
        storage::disk("public")?.delete(&antiga).await?;
    }
    inertia::flash("aviso", "Foto removida.")?;
    Ok(redirect!(produtos::edit, produto))
}

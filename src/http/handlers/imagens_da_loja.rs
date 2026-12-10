//! Logo e banner da loja (configuração): o cardápio digital abre com eles. Mandar de novo troca.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::{Request, UploadedFile};
use laravel::inertia;
use laravel::prelude::*;
use laravel::storage;
use laravel::validation::ValidatesRequest;

use crate::acesso::{autorizar, exigir, loja_ativa};
use crate::http::handlers::configuracoes;
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[laravel::input]
pub struct ImagemDaLoja {
    #[validate(
        required.message("Escolha a imagem."),
        image.message("Use uma imagem JPG, PNG ou WebP."),
        max_kilobytes(4096).message("A imagem pode ter até 4 MB.")
    )]
    imagem: UploadedFile,
}

impl ValidatesRequest for ImagemDaLoja {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::Configuracao).await
    }
}

/// Grava o caminho novo na coluna da imagem e devolve o antigo, para apagar o arquivo.
async fn trocar(loja: i64, imagem: &str, novo: Option<String>) -> laravel::Result<Option<String>> {
    em_loja(loja, async |tx| {
        let antigo = match imagem {
            "logo" => {
                let antigo = db::query!(tx, "SELECT logo FROM configuracoes_loja FOR UPDATE")
                    .select_as::<(Option<String>,)>()
                    .await?
                    .into_iter()
                    .next()
                    .and_then(|(caminho,)| caminho);
                db::query!(tx, "UPDATE configuracoes_loja SET logo = {novo}, updated_at = now()")
                    .update()
                    .await?;
                antigo
            }
            "banner" => {
                let antigo = db::query!(tx, "SELECT banner FROM configuracoes_loja FOR UPDATE")
                    .select_as::<(Option<String>,)>()
                    .await?
                    .into_iter()
                    .next()
                    .and_then(|(caminho,)| caminho);
                db::query!(tx, "UPDATE configuracoes_loja SET banner = {novo}, updated_at = now()")
                    .update()
                    .await?;
                antigo
            }
            _ => return Err(laravel::abort(404)),
        };
        Ok(antigo)
    })
    .await
}

fn nome(imagem: &str) -> &'static str {
    if imagem == "logo" { "Logo" } else { "Banner" }
}

pub async fn store(Params(imagem): Params<String>, Valid(dados): Valid<ImagemDaLoja>) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    if !matches!(imagem.as_str(), "logo" | "banner") {
        laravel::abort!(404);
    }
    let caminho = dados.imagem.store(format!("lojas/{loja}")).disk("public").await?;
    let antigo = match trocar(loja, &imagem, Some(caminho.clone())).await {
        Ok(antigo) => antigo,
        Err(erro) => {
            storage::disk("public")?.delete(&caminho).await?;
            return Err(erro);
        }
    };
    if let Some(antigo) = antigo {
        storage::disk("public")?.delete(&antigo).await?;
    }
    inertia::flash("aviso", format!("{} salvo.", nome(&imagem)))?;
    Ok(redirect!(configuracoes::edit))
}

pub async fn destroy(usuario: Authenticated<User>, Params(imagem): Params<String>) -> laravel::Result<Redirect> {
    exigir(usuario.id, Permissao::Configuracao).await?;
    let loja = loja_ativa()?;
    if let Some(antigo) = trocar(loja, &imagem, None).await? {
        storage::disk("public")?.delete(&antigo).await?;
    }
    inertia::flash("aviso", format!("{} removido.", nome(&imagem)))?;
    Ok(redirect!(configuracoes::edit))
}

//! Categorias do catálogo (H26, RF-12 CA1): Proprietário e Gerente editam; quem vê produtos só vê.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Request;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};
use serde::Serialize;

use crate::acesso::{autorizar, exigir, loja_ativa, perfil_na_loja};
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[derive(Debug, Serialize, db::FromRow)]
pub struct Categoria {
    pub id: i64,
    pub nome: String,
    pub ordem: i32,
}

#[laravel::input]
pub struct NomeDaCategoria {
    #[validate(
        required.message("Informe o nome da categoria."),
        max_length(60).message("Use no máximo 60 caracteres.")
    )]
    nome: String,
}

impl ValidatesRequest for NomeDaCategoria {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::ProdutosEditar).await
    }
}

pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::ProdutosVer).await?;
    let loja = loja_ativa()?;
    let categorias = em_loja(loja, async |tx| {
        db::query!(tx, "SELECT id, nome, ordem FROM categorias ORDER BY ordem, id")
            .select_as::<Categoria>()
            .await
    })
    .await?;
    let pode_editar = perfil_na_loja(loja, usuario.id as i64)
        .await?
        .is_some_and(|perfil| perfil.permissoes().contains(&Permissao::ProdutosEditar));

    Ok(inertia::render("Categorias/Index", props! { categorias, pode_editar }))
}

/// Categoria nova entra no fim da lista.
pub async fn store(Valid(nova): Valid<NomeDaCategoria>) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    let nome = nova.nome.trim().to_string();
    let criada = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "INSERT INTO categorias (tenant_id, nome, ordem, created_at, updated_at)
             VALUES ({loja}, {nome}, (SELECT coalesce(max(ordem) + 1, 0) FROM categorias), now(), now())"
        )
        .insert()
        .await
    })
    .await;
    match criada {
        Err(erro) if db::is_unique_violation(&erro) => invalid!(nome => "Já existe uma categoria com esse nome."),
        resultado => resultado?,
    };

    inertia::flash("aviso", format!("Categoria {nome} criada."))?;
    Ok(redirect!(index))
}

pub async fn update(Params(id): Params<i64>, Valid(alterada): Valid<NomeDaCategoria>) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    let nome = alterada.nome.trim().to_string();
    let alteradas = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE categorias SET nome = {nome}, updated_at = now() WHERE id = {id} AND tenant_id = {loja}"
        )
        .update()
        .await
    })
    .await;
    let alteradas = match alteradas {
        Err(erro) if db::is_unique_violation(&erro) => invalid!(nome => "Já existe uma categoria com esse nome."),
        resultado => resultado?,
    };
    if alteradas == 0 {
        laravel::abort!(404);
    }

    inertia::flash("aviso", "Categoria salva.")?;
    Ok(redirect!(index))
}

/// Categoria com produto não sai (CA2): a chave estrangeira dos produtos recusa, e a pessoa vê o motivo.
pub async fn destroy(usuario: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    exigir(usuario.id, Permissao::ProdutosEditar).await?;
    let loja = loja_ativa()?;
    let apagadas = em_loja(loja, async |tx| {
        db::query!(tx, "DELETE FROM categorias WHERE id = {id} AND tenant_id = {loja}")
            .delete()
            .await
    })
    .await;
    let apagadas = match apagadas {
        Err(erro) if db::is_foreign_key_violation(&erro) => {
            invalid!(categoria => "Essa categoria tem produtos. Mude os produtos de categoria antes de excluir.")
        }
        resultado => resultado?,
    };
    if apagadas == 0 {
        laravel::abort!(404);
    }

    inertia::flash("aviso", "Categoria excluída.")?;
    Ok(redirect!(index))
}

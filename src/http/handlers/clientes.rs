//! Clientes da loja (H47, RF-25 CA1 e CA2). Quem vende cadastra e consulta (Proprietário, Gerente e
//! Vendedor, D-42); o contador não vê dado pessoal de cliente.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Request;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};
use serde::Serialize;

use crate::acesso::{autorizar, exigir, loja_ativa};
use crate::clientes::{validar_documento, validar_telefone};
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[derive(Debug, Serialize, db::FromRow)]
pub struct Cliente {
    pub id: i64,
    pub nome: String,
    pub telefone: String,
    pub documento: Option<String>,
}

#[laravel::input]
pub struct DadosDoCliente {
    #[validate(required.message("Informe o nome."), max_length(120).message("Use no máximo 120 caracteres."))]
    nome: String,
    #[validate(required.message("Informe o telefone com DDD."))]
    telefone: String,
    documento: Option<String>,
}

impl ValidatesRequest for DadosDoCliente {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::VendasCriar).await
    }
}

pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::VendasCriar).await?;
    let clientes = em_loja(loja_ativa()?, async |tx| {
        db::query!(
            tx,
            "SELECT id, nome, telefone, documento FROM clientes ORDER BY nome, id"
        )
        .select_as::<Cliente>()
        .await
    })
    .await?;
    Ok(inertia::render("Clientes/Index", props! { clientes }))
}

pub async fn store(Valid(dados): Valid<DadosDoCliente>) -> laravel::Result<Redirect> {
    let telefone = match validar_telefone(&dados.telefone) {
        Ok(telefone) => telefone,
        Err(erro) => invalid!(telefone => erro),
    };
    let documento = match validar_documento(dados.documento.as_deref()) {
        Ok(documento) => documento,
        Err(erro) => invalid!(documento => erro),
    };
    let nome = dados.nome.trim().to_string();
    let loja = loja_ativa()?;
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "INSERT INTO clientes (tenant_id, nome, telefone, documento, created_at, updated_at)
             VALUES ({loja}, {nome}, {telefone}, {documento}, now(), now())"
        )
        .insert()
        .await
    })
    .await?;
    inertia::flash("aviso", format!("Cliente {nome} cadastrado."))?;
    Ok(redirect!(index))
}

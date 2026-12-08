//! Fornecedores da loja (H53, RF-12 CA2): nome, CPF ou CNPJ opcional e contato. Só quem tem
//! `estoque_editar` (Proprietário e Gerente) vê e cadastra; vendedor e contador não acessam (D-47).

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Request;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};
use serde::Serialize;

use crate::acesso::{autorizar, exigir, loja_ativa};
use crate::clientes::validar_documento;
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[derive(Debug, Serialize, db::FromRow)]
pub struct Fornecedor {
    pub id: i64,
    pub nome: String,
    pub documento: Option<String>,
    pub contato: String,
}

#[laravel::input]
pub struct DadosDoFornecedor {
    #[validate(
        required.message("Informe o nome do fornecedor."),
        max_length(120).message("Use no máximo 120 caracteres.")
    )]
    nome: String,
    documento: Option<String>,
    #[validate(
        required.message("Informe o contato: telefone, e-mail ou nome de quem atende."),
        max_length(120).message("Use no máximo 120 caracteres.")
    )]
    contato: String,
}

impl ValidatesRequest for DadosDoFornecedor {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::EstoqueEditar).await
    }
}

pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::EstoqueEditar).await?;
    let loja = loja_ativa()?;
    let fornecedores = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT id, nome, documento, contato FROM fornecedores ORDER BY lower(nome), id"
        )
        .select_as::<Fornecedor>()
        .await
    })
    .await?;
    Ok(inertia::render("Fornecedores/Index", props! { fornecedores }))
}

/// Nome, documento só com dígitos e contato, já conferidos.
fn conferir(dados: DadosDoFornecedor) -> laravel::Result<(String, Option<String>, String)> {
    let documento = match validar_documento(dados.documento.as_deref()) {
        Ok(documento) => documento,
        Err(erro) => invalid!(documento => erro),
    };
    Ok((
        dados.nome.trim().to_string(),
        documento,
        dados.contato.trim().to_string(),
    ))
}

pub async fn store(Valid(dados): Valid<DadosDoFornecedor>) -> laravel::Result<Redirect> {
    let (nome, documento, contato) = conferir(dados)?;
    let loja = loja_ativa()?;
    let criado = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "INSERT INTO fornecedores (tenant_id, nome, documento, contato, created_at, updated_at)
             VALUES ({loja}, {nome}, {documento}, {contato}, now(), now())"
        )
        .insert()
        .await
    })
    .await;
    match criado {
        Err(erro) if db::is_unique_violation(&erro) => invalid!(nome => "Já existe um fornecedor com esse nome."),
        resultado => resultado?,
    };
    inertia::flash("aviso", "Fornecedor cadastrado.")?;
    Ok(redirect!(index))
}

pub async fn update(Params(id): Params<i64>, Valid(dados): Valid<DadosDoFornecedor>) -> laravel::Result<Redirect> {
    let (nome, documento, contato) = conferir(dados)?;
    let loja = loja_ativa()?;
    let alterado = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE fornecedores SET nome = {nome}, documento = {documento}, contato = {contato}, updated_at = now()
             WHERE id = {id}"
        )
        .update()
        .await
    })
    .await;
    match alterado {
        Err(erro) if db::is_unique_violation(&erro) => invalid!(nome => "Já existe um fornecedor com esse nome."),
        Ok(0) => laravel::abort!(404),
        resultado => resultado?,
    };
    inertia::flash("aviso", "Fornecedor salvo.")?;
    Ok(redirect!(index))
}

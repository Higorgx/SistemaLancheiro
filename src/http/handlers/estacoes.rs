//! Estações da cozinha (H43, RF-07): nome, impressora (opcional) e qual é a padrão. Duas estações
//! podem usar a mesma impressora.

use laravel::db;
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};
use serde::Serialize;

use crate::acesso::{autorizar, loja_ativa};
use crate::http::handlers::impressoras;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[derive(Debug, Serialize, db::FromRow)]
pub struct Estacao {
    pub id: i64,
    pub nome: String,
    pub impressora_id: Option<i64>,
    pub padrao: bool,
}

#[laravel::input]
pub struct DadosDaEstacao {
    #[validate(required.message("Informe o nome da estação."), max_length(40).message("Use no máximo 40 caracteres."))]
    nome: String,
    impressora_id: Option<i64>,
    #[serde(default)]
    padrao: bool,
}

impl ValidatesRequest for DadosDaEstacao {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::Impressoras).await
    }
}

/// Grava a estação; a primeira da loja vira a padrão, e marcar outra como padrão desmarca a anterior.
async fn gravar(id: Option<i64>, dados: DadosDaEstacao) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    let (nome, impressora, padrao) = (dados.nome.trim().to_string(), dados.impressora_id, dados.padrao);
    let gravado = em_loja(loja, async |tx| {
        let tem_padrao = db::query!(
            tx,
            "SELECT EXISTS (SELECT 1 FROM estacoes WHERE padrao AND id IS DISTINCT FROM {id})"
        )
        .scalar::<bool>()
        .await?
        .unwrap_or(false);
        let padrao = padrao || !tem_padrao;
        if padrao {
            db::query!(
                tx,
                "UPDATE estacoes SET padrao = false, updated_at = now() WHERE padrao"
            )
            .update()
            .await?;
        }
        let alteradas = match id {
            Some(id) => {
                db::query!(
                    tx,
                    "UPDATE estacoes SET nome = {nome}, impressora_id = {impressora}, padrao = {padrao},
                     updated_at = now() WHERE id = {id}"
                )
                .update()
                .await?
            }
            None => {
                db::query!(
                    tx,
                    "INSERT INTO estacoes (tenant_id, nome, impressora_id, padrao, created_at, updated_at)
                     VALUES ({loja}, {nome}, {impressora}, {padrao}, now(), now())"
                )
                .insert()
                .await?;
                1
            }
        };
        Ok(alteradas)
    })
    .await;
    match gravado {
        Err(erro) if db::is_unique_violation(&erro) => invalid!(nome => "Já existe uma estação com esse nome."),
        Err(erro) if db::is_foreign_key_violation(&erro) => {
            invalid!(impressora_id => "Escolha uma impressora desta loja.")
        }
        Ok(0) => return Err(laravel::abort(404)),
        resultado => resultado?,
    };
    inertia::flash("aviso", "Estação salva.")?;
    Ok(redirect!(impressoras::index))
}

pub async fn store(Valid(dados): Valid<DadosDaEstacao>) -> laravel::Result<Redirect> {
    gravar(None, dados).await
}

pub async fn update(Params(estacao): Params<i64>, Valid(dados): Valid<DadosDaEstacao>) -> laravel::Result<Redirect> {
    gravar(Some(estacao), dados).await
}

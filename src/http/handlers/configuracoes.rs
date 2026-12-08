//! Configuração geral da loja (RF-01 CA3, H17). Só o Proprietário (RN-14).

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use serde_json::json;

use crate::acesso::{exigir_proprietario, loja_ativa};
use crate::models::{ConfiguracaoLoja, Loja, Modulos, User};
use crate::tenant::{em_loja, na_plataforma};

#[laravel::input]
#[validate(authenticated)]
pub struct AlterarConfiguracao {
    #[validate(required.message("Informe o nome da loja."), max_length(120))]
    nome: String,
    #[validate(max_length(20).message("Use no máximo 20 caracteres."))]
    telefone: Option<String>,
    modulos: Modulos,
}

pub async fn edit(usuario: Authenticated<User>) -> laravel::Result<Page> {
    exigir_proprietario(usuario.id).await?;
    let loja = loja_ativa()?;
    let (nome, configuracao) = em_loja(loja, async |_| {
        let nome = Loja::find(loja).await?.ok_or_else(|| laravel::abort(404))?.nome;
        let configuracao = ConfiguracaoLoja::query()
            .first()
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        Ok((nome, configuracao))
    })
    .await?;

    Ok(inertia::render(
        "Configuracoes/Edit",
        json!({
            "nome": nome,
            "telefone": configuracao.telefone,
            "modelo": configuracao.modelo,
            "modulos": configuracao.modulos,
        }),
    ))
}

pub async fn update(
    usuario: Authenticated<User>,
    Valid(dados): Valid<AlterarConfiguracao>,
) -> laravel::Result<Redirect> {
    exigir_proprietario(usuario.id).await?;
    let loja = loja_ativa()?;
    let telefone = dados.telefone.filter(|telefone| !telefone.trim().is_empty());
    let modulos = serde_json::to_string(&dados.modulos)?;
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE configuracoes_loja SET telefone = {telefone}, modulos = CAST({modulos} AS jsonb), updated_at = now()"
        )
        .update()
        .await
    })
    .await?;
    // O nome fica em `lojas`, tabela da plataforma.
    let nome = dados.nome;
    na_plataforma(async |tx| {
        db::query!(
            tx,
            "UPDATE lojas SET nome = {nome}, updated_at = now() WHERE id = {loja}"
        )
        .update()
        .await
    })
    .await?;

    inertia::flash("aviso", "Configurações salvas.")?;
    Ok(redirect!(edit))
}

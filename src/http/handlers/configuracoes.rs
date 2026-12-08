//! Configuração geral da loja (RF-01 CA3, H17). Só o Proprietário (RN-14).

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;
use serde_json::json;

use crate::acesso::{exigir_proprietario, loja_ativa};
use crate::models::{ConfiguracaoLoja, Loja, Modulos, User};
use crate::tenant::{em_loja, na_plataforma};

#[laravel::input]
pub struct AlterarConfiguracao {
    #[validate(required.message("Informe o nome da loja."), max_length(120).message("Use no máximo 120 caracteres."))]
    nome: String,
    #[validate(max_length(20).message("Use no máximo 20 caracteres."))]
    telefone: Option<String>,
    modulos: Modulos,
}

// A permissão vem antes da validação: quem não é Proprietário recebe 403, nunca os erros do formulário.
impl ValidatesRequest for AlterarConfiguracao {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        so_proprietario(request).await
    }
}

/// `authorize` dos formulários de configuração: 401 sem login, 403 sem ser Proprietário (RN-14).
pub async fn so_proprietario(request: &Request) -> laravel::Result<bool> {
    let usuario = request.user::<User>().await?.ok_or_else(|| laravel::abort(401))?;
    exigir_proprietario(usuario.id).await?;
    Ok(true)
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
    let alteradas = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE configuracoes_loja SET telefone = {telefone}, modulos = CAST({modulos} AS jsonb), updated_at = now()
             WHERE tenant_id = {loja}"
        )
        .update()
        .await
    })
    .await?;
    if alteradas == 0 {
        return Err(laravel::abort(404));
    }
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

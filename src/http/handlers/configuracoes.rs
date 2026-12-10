//! Configuração geral da loja (RF-01 CA3, H17). Só o Proprietário (RN-14).

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;
use serde_json::json;

use crate::acesso::{autorizar, exigir, loja_ativa};
use crate::models::{ConfiguracaoLoja, Loja, Modulos, User};
use crate::permissoes::Permissao;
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
        autorizar(request, Permissao::Configuracao).await
    }
}

/// Endereço do logo e do banner da loja, quando cadastrados.
pub async fn imagens(loja: i64) -> laravel::Result<serde_json::Value> {
    let (logo, banner) = em_loja(loja, async |tx| {
        Ok(db::query!(
            tx,
            "SELECT '/storage/' || logo, '/storage/' || banner FROM configuracoes_loja"
        )
        .select_as::<(Option<String>, Option<String>)>()
        .await?
        .into_iter()
        .next()
        .unwrap_or((None, None)))
    })
    .await?;
    Ok(json!({ "logo": logo, "banner": banner }))
}

pub async fn edit(usuario: Authenticated<User>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::Configuracao).await?;
    let loja = loja_ativa()?;
    let (nome, configuracao, endereco) = em_loja(loja, async |tx| {
        let nome = Loja::find(loja).await?.ok_or_else(|| laravel::abort(404))?.nome;
        let configuracao = ConfiguracaoLoja::query()
            .first()
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        let endereco = db::query!(
            tx,
            "SELECT endereco::text, latitude::float8, longitude::float8,
                    taxa_de_servico_percentual::float8, horarios::text, abertura
             FROM configuracoes_loja"
        )
        .select_as::<(Option<String>, Option<f64>, Option<f64>, f64, String, String)>()
        .await?
        .pop()
        .unwrap_or((None, None, None, 0.0, "[]".to_string(), "automatica".to_string()));
        Ok((nome, configuracao, endereco))
    })
    .await?;

    Ok(inertia::render(
        "Configuracoes/Edit",
        json!({
            "nome": nome,
            "telefone": configuracao.telefone,
            "modelo": configuracao.modelo,
            "modulos": configuracao.modulos,
            // O que a plataforma bloqueia aparece com o motivo, não some (H152).
            "bloqueios": crate::plataforma::funcionalidades::regras(loja).await?.bloqueios(),
            "imagens": imagens(loja).await?,
            "endereco": endereco.0.map(|texto| serde_json::from_str::<serde_json::Value>(&texto)).transpose()?,
            // Pino da loja no mapa do endereço; a entrega por distância conta daqui.
            "local": endereco.1.zip(endereco.2).map(|(latitude, longitude)| json!({ "latitude": latitude, "longitude": longitude })),
            // Taxa de serviço da mesa (H125), junto com as outras parametrizações da loja.
            "taxa_de_servico": endereco.3,
            // Abertura da loja (H180): modo e os horários da abertura automática.
            "abertura": endereco.5,
            "horarios": serde_json::from_str::<serde_json::Value>(&endereco.4)?,
        }),
    ))
}

pub async fn update(
    usuario: Authenticated<User>,
    Valid(dados): Valid<AlterarConfiguracao>,
) -> laravel::Result<Redirect> {
    exigir(usuario.id, Permissao::Configuracao).await?;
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

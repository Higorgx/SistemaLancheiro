//! Perfis personalizados com permissões e limite de desconto (H22, RF-19 CA2, RN-04).

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Request;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};
use serde::Serialize;

use crate::acesso::{autorizar, exigir, loja_ativa};
use crate::models::{ConfiguracaoLoja, User};
use crate::permissoes::{self, Permissao, personalizaveis};
use crate::tenant::em_loja;

#[laravel::input]
pub struct NovoPerfil {
    #[validate(
        required.message("Informe o nome do perfil."),
        max_length(60).message("Use no máximo 60 caracteres.")
    )]
    nome: String,
    /// Ausente quando nenhuma caixa é marcada: perfil sem permissão.
    permissoes: Option<Vec<Permissao>>,
    #[validate(
        min_value(0).message("O limite vai de 0 a 100%."),
        max_value(100).message("O limite vai de 0 a 100%.")
    )]
    limite_desconto: Option<i16>,
}

impl ValidatesRequest for NovoPerfil {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::UsuariosGerenciar).await
    }
}

#[derive(Debug, Serialize, db::FromRow)]
struct PerfilDaLoja {
    id: i64,
    nome: String,
    chave: Option<String>,
    #[db(json)]
    permissoes: Vec<String>,
    limite_desconto: Option<i16>,
}

async fn modulo_ligado(loja: i64) -> laravel::Result<bool> {
    Ok(em_loja(loja, async |_| ConfiguracaoLoja::query().first().await)
        .await?
        .is_some_and(|configuracao| configuracao.modulos.perfis_personalizados))
}

pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::UsuariosGerenciar).await?;
    let loja = loja_ativa()?;
    let perfis = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT id, nome, chave, permissoes, limite_desconto FROM perfis ORDER BY id"
        )
        .select_as::<PerfilDaLoja>()
        .await
    })
    .await?;
    let modulo_ligado = modulo_ligado(loja).await?;
    let personalizaveis = personalizaveis();

    Ok(inertia::render(
        "Perfis/Index",
        props! { perfis, personalizaveis, modulo_ligado },
    ))
}

pub async fn store(Valid(novo): Valid<NovoPerfil>) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    // CA3: com o módulo desligado, a loja fica só com os quatro perfis padrão.
    if !modulo_ligado(loja).await? {
        invalid!(nome => "Ligue o módulo \"Perfis personalizados\" nas configurações para criar perfis.");
    }
    let escolhidas = novo.permissoes.clone().unwrap_or_default();
    if escolhidas
        .iter()
        .any(|permissao| !personalizaveis().contains(permissao))
    {
        invalid!(permissoes => "Essa permissão é só do Proprietário.");
    }
    let nomes: Vec<String> = escolhidas.iter().copied().map(permissoes::nome).collect();
    let lista = serde_json::to_string(&nomes)?;
    let (nome, limite) = (novo.nome.trim().to_string(), novo.limite_desconto);

    let criado = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "INSERT INTO perfis (tenant_id, nome, permissoes, limite_desconto, created_at, updated_at)
             VALUES ({loja}, {nome}, CAST({lista} AS jsonb), {limite}, now(), now())"
        )
        .insert()
        .await
    })
    .await;
    match criado {
        Err(erro) if db::is_unique_violation(&erro) => {
            invalid!(nome => "Já existe um perfil com esse nome.");
        }
        resultado => {
            resultado?;
        }
    }

    inertia::flash("aviso", format!("Perfil {} criado.", novo.nome.trim()))?;
    Ok(redirect!(index))
}

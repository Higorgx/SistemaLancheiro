//! Lojas do usuário logado e loja ativa da requisição (RN-01, RF-19).

use laravel::db;
use laravel::str::Uuid;
use serde::Serialize;

use crate::tenant::{em_loja, na_plataforma};

/// Chave da sessão com o id da loja escolhida.
pub const SESSAO_LOJA: &str = "loja_id";
const CONTEXTO_LOJA: &str = "loja_ativa";

#[derive(Debug, Clone, Serialize, db::FromRow)]
pub struct LojaResumo {
    pub id: i64,
    pub nome: String,
    pub public_id: Uuid,
}

/// Lojas em que o usuário tem vínculo ativo, em ordem de nome.
pub async fn lojas_do_usuario(usuario_id: u64) -> laravel::Result<Vec<LojaResumo>> {
    let usuario_id = usuario_id as i64;
    na_plataforma(async |tx| {
        db::query!(
            tx,
            "SELECT l.id, l.nome, l.public_id
             FROM vinculos_loja_usuario v
             JOIN lojas l ON l.id = v.tenant_id
             WHERE v.usuario_id = {usuario_id} AND v.ativo
             ORDER BY l.nome, l.id"
        )
        .select_as::<LojaResumo>()
        .await
    })
    .await
}

/// Guarda a loja ativa da requisição, já conferida contra os vínculos do usuário.
pub fn definir_loja_ativa(loja: &LojaResumo) {
    laravel::context::add_hidden(CONTEXTO_LOJA, loja.id);
}

/// Loja ativa da requisição. Só existe nas rotas protegidas por `exigir_loja`.
pub fn loja_ativa() -> laravel::Result<i64> {
    laravel::context::get_hidden::<i64>(CONTEXTO_LOJA).ok_or_else(|| laravel::abort(404))
}

/// Perfil da pessoa numa loja: a chave decide o que ela pode abrir (matriz de permissões em
/// docs/requisitos.md); o nome aparece no menu da pessoa.
#[derive(Debug, Clone, Serialize, db::FromRow)]
pub struct PerfilNaLoja {
    /// Vazio em perfil criado pela loja; só os quatro perfis de fábrica têm chave.
    pub chave: Option<String>,
    pub nome: String,
}

pub async fn perfil_na_loja(loja: i64, usuario_id: i64) -> laravel::Result<Option<PerfilNaLoja>> {
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT p.chave, p.nome FROM vinculos_loja_usuario v JOIN perfis p ON p.id = v.perfil_id
             WHERE v.usuario_id = {usuario_id} AND v.ativo"
        )
        .select_as::<PerfilNaLoja>()
        .await
        .map(|perfis| perfis.into_iter().next())
    })
    .await
}

/// 403 se o perfil da pessoa na loja ativa não for um dos `chaves` (matriz de permissões).
async fn exigir_perfil(usuario_id: u64, chaves: &[&str]) -> laravel::Result<()> {
    let perfil = perfil_na_loja(loja_ativa()?, usuario_id as i64).await?;
    match perfil.and_then(|perfil| perfil.chave) {
        Some(chave) if chaves.contains(&chave.as_str()) => Ok(()),
        _ => Err(laravel::abort(403)),
    }
}

/// Só quem vende abre o PDV: o Contador não cria venda nem opera caixa (matriz de permissões).
pub async fn exigir_quem_vende(usuario_id: u64) -> laravel::Result<()> {
    exigir_perfil(usuario_id, &["proprietario", "gerente", "vendedor"]).await
}

/// Configuração geral da loja é só do Proprietário (RN-14).
pub async fn exigir_proprietario(usuario_id: u64) -> laravel::Result<()> {
    exigir_perfil(usuario_id, &["proprietario"]).await
}

//! Lojas do usuário logado e loja ativa da requisição (RN-01, RF-19).

use laravel::db;
use laravel::str::Uuid;
use serde::Serialize;

use crate::tenant::na_plataforma;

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

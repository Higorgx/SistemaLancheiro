//! Administrador da plataforma (início da F15, RF-22): vê todas as lojas, sem entrar nos dados
//! delas. Entrar numa loja para suporte é a H94, com acesso explícito e auditado.

use laravel::db;
use serde::Serialize;

use crate::tenant::na_plataforma;

pub async fn eh_administrador(usuario_id: u64) -> laravel::Result<bool> {
    let usuario_id = usuario_id as i64;
    na_plataforma(async |tx| {
        db::query!(
            tx,
            "SELECT EXISTS (SELECT 1 FROM administradores_da_plataforma WHERE usuario_id = {usuario_id})"
        )
        .scalar::<bool>()
        .await
    })
    .await
    .map(|existe| existe.unwrap_or(false))
}

/// Recusa com 403 quem não é administrador.
pub async fn exigir_administrador(usuario_id: u64) -> laravel::Result<()> {
    if eh_administrador(usuario_id).await? {
        Ok(())
    } else {
        Err(laravel::abort(403))
    }
}

#[derive(Debug, Serialize, db::FromRow)]
pub struct LojaDaPlataforma {
    pub id: i64,
    pub nome: String,
    pub criada_em: String,
    pub pessoas: i64,
}

/// Todas as lojas, da mais nova para a mais antiga, com o número de pessoas com acesso ativo.
pub async fn lojas() -> laravel::Result<Vec<LojaDaPlataforma>> {
    na_plataforma(async |tx| {
        db::query!(
            tx,
            "SELECT l.id, l.nome, to_char(l.created_at AT TIME ZONE 'America/Sao_Paulo', 'DD/MM/YYYY') AS criada_em,
                    (SELECT count(*) FROM vinculos_loja_usuario v JOIN users u ON u.id = v.usuario_id
                     WHERE v.tenant_id = l.id AND v.ativo AND NOT u.tecnico) AS pessoas
             FROM lojas l
             ORDER BY l.created_at DESC, l.id DESC"
        )
        .select_as::<LojaDaPlataforma>()
        .await
    })
    .await
}

/// Marca a pessoa como administradora da plataforma. Repetir não duplica.
pub async fn promover(usuario_id: u64) -> laravel::Result<()> {
    let usuario_id = usuario_id as i64;
    na_plataforma(async |tx| {
        db::query!(
            tx,
            "INSERT INTO administradores_da_plataforma (usuario_id) VALUES ({usuario_id})
             ON CONFLICT (usuario_id) DO NOTHING"
        )
        .statement()
        .await
    })
    .await?;
    Ok(())
}

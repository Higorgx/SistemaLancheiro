//! Liberação de CMV e margem ao Gerente (H89, RF-21 CA3, RN-13): só o Proprietário liga e desliga,
//! e cada mudança vai para a auditoria.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Request;
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;

use crate::acesso::{autorizar, loja_ativa};
use crate::http::handlers::relatorio_de_vendas;
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[laravel::input]
pub struct Liberacao {
    #[serde(default)]
    liberada: bool,
}

impl ValidatesRequest for Liberacao {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::LucroVer).await
    }
}

pub async fn update(usuario: Authenticated<User>, Valid(dados): Valid<Liberacao>) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    let (liberada, usuario_id) = (dados.liberada, usuario.id as i64);
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE configuracoes_loja SET margem_liberada_ao_gerente = {liberada}, updated_at = now()"
        )
        .update()
        .await?;
        let motivo = if liberada {
            "CMV e margem liberados ao Gerente."
        } else {
            "CMV e margem retirados do Gerente."
        };
        db::query!(
            tx,
            "INSERT INTO auditorias (tenant_id, acao, usuario_id, autorizador_id, motivo, created_at, updated_at)
             VALUES ({loja}, 'margem_do_gerente', {usuario_id}, {usuario_id}, {motivo}, now(), now())"
        )
        .insert()
        .await
    })
    .await?;
    Ok(redirect!(relatorio_de_vendas::index))
}

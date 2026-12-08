//! Catálogo versionado para o PDV guardar no aparelho (H30, RF-03 CA4, RF-23, D-07).

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::StatusCode;
use laravel::prelude::*;

use crate::acesso::{exigir, loja_ativa};
use crate::catalogo;
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[laravel::query]
pub struct VersaoDoAparelho {
    /// Versão que o aparelho já tem; sem ela (ou inválida), o aparelho não tem catálogo nenhum.
    #[validate(min_value(0))]
    versao: Option<i64>,
}

/// Catálogo inteiro quando a loja tem versão mais nova que a do aparelho; 204 quando não tem (CA2).
/// Tudo sai de uma transação da loja ativa: nada de outra loja entra (CA3).
pub async fn index(
    usuario: Authenticated<User>,
    Query(aparelho): Query<VersaoDoAparelho>,
) -> laravel::Result<Response> {
    exigir(usuario.id, Permissao::ProdutosVer).await?;
    let loja = loja_ativa()?;
    // Aparelho sem catálogo recebe o da loja mesmo na versão 0 (loja que nunca mudou o catálogo).
    let do_aparelho = aparelho.versao.unwrap_or(-1);

    let catalogo = em_loja(loja, async |tx| {
        let versao = db::query!(tx, "SELECT versao FROM versoes_do_catalogo")
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        if versao <= do_aparelho {
            return Ok(None);
        }
        let catalogo = catalogo::atual(tx, versao).await?;
        // Cópia da versão servida: a venda feita com ela é conferida por ela (H33 CA2).
        let dados = serde_json::to_string(&catalogo)?;
        db::query!(
            tx,
            "INSERT INTO catalogos_servidos (tenant_id, versao, dados, created_at, updated_at)
             VALUES ({loja}, {versao}, {dados}::jsonb, now(), now())
             ON CONFLICT (tenant_id, versao) DO NOTHING"
        )
        .insert()
        .await?;
        Ok(Some(catalogo))
    })
    .await?;

    Ok(match catalogo {
        Some(catalogo) => Json(catalogo).into_response(),
        None => StatusCode::NO_CONTENT.into_response(),
    })
}

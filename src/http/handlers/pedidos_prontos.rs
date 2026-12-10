//! "Pronto" na cozinha tira o pedido da fila (H34 CA2).

use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;

use crate::acesso::{exigir, loja_ativa};
use crate::http::handlers::cozinha;
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

pub async fn update(usuario: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    exigir(usuario.id, Permissao::VendasCriar).await?;
    let loja = loja_ativa()?;
    let prontos = em_loja(loja, async |tx| {
        let retirada = db::query!(
            tx,
            "UPDATE vendas SET pronta_em = now(), updated_at = now()
             WHERE id = {id} AND tenant_id = {loja} AND pronta_em IS NULL
             RETURNING tipo_de_entrega IS NOT DISTINCT FROM 'retirada' AND levar_na_mesa IS NULL
                       AND situacao NOT IN ('cancelada', 'estornada')"
        )
        .scalar::<bool>()
        .await?;
        if retirada == Some(true) {
            crate::whatsapp::avisar_status(tx, id, "pronto").await?;
        }
        Ok(u64::from(retirada.is_some()))
    })
    .await?;
    if prontos == 0 {
        laravel::abort!(404);
    }

    Ok(redirect!(cozinha::index))
}

/// Desfaz o "Pronto" (H140): o pedido volta para a fila, na ordem de chegada, só nos primeiros
/// minutos. O aviso de pronto já enviado ao cliente pelo WhatsApp não volta.
pub async fn destroy(usuario: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    exigir(usuario.id, Permissao::VendasCriar).await?;
    let loja = loja_ativa()?;
    let minutos = cozinha::MINUTOS_PARA_DESFAZER;
    let voltou = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE vendas SET pronta_em = NULL, updated_at = now()
             WHERE id = {id} AND pronta_em > now() - make_interval(mins => {minutos}::int)"
        )
        .update()
        .await
    })
    .await?;
    if voltou == 0 {
        laravel::abort!(404);
    }
    Ok(redirect!(cozinha::index))
}

//! Conclusão do inventário (H57, RF-13 CA4): para cada insumo contado, grava o saldo do sistema e a
//! diferença e ajusta o saldo pelo movimento `inventario`. Insumo não contado não muda (D-51).

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::acesso::{exigir, loja_ativa};
use crate::estoque::{Movimento, movimentar};
use crate::http::handlers::inventarios;
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

pub async fn store(usuario: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    exigir(usuario.id, Permissao::EstoqueEditar).await?;
    let (loja, usuario_id) = (loja_ativa()?, usuario.id as i64);
    let resultado = em_loja(loja, async |tx| {
        let aberto = db::query!(
            tx,
            "SELECT concluido_em IS NULL FROM inventarios WHERE id = {id} FOR UPDATE"
        )
        .scalar::<bool>()
        .await?;
        match aberto {
            None => return Ok(Err(None)),
            Some(false) => return Ok(Err(Some("Este inventário já foi concluído."))),
            Some(true) => {}
        }
        // Em ordem de insumo, como a baixa da venda: duas transações não se travam.
        let contados = db::query!(
            tx,
            "SELECT id, insumo_id, (contado * 1000)::bigint FROM itens_do_inventario
             WHERE inventario_id = {id} AND contado IS NOT NULL ORDER BY insumo_id"
        )
        .select_as::<(i64, i64, i64)>()
        .await?;
        if contados.is_empty() {
            return Ok(Err(Some("Conte pelo menos um insumo antes de concluir.")));
        }
        for (item, insumo, contado) in contados {
            let saldo = db::query!(
                tx,
                "SELECT (saldo * 1000)::bigint FROM insumos WHERE id = {insumo} FOR UPDATE"
            )
            .scalar::<i64>()
            .await?
            .ok_or_else(|| laravel::Error::msg("insumo do inventário sumiu"))?;
            let diferenca = contado - saldo;
            db::query!(
                tx,
                "UPDATE itens_do_inventario SET saldo_no_sistema = {saldo}::numeric / 1000,
                        diferenca = {diferenca}::numeric / 1000, updated_at = now()
                 WHERE id = {item}"
            )
            .update()
            .await?;
            if diferenca != 0 {
                let movimento = Movimento {
                    insumo,
                    tipo: "inventario",
                    quantidade: diferenca,
                    venda: None,
                    auditoria_id: None,
                    motivo: None,
                    inventario_id: Some(id),
                    usuario_id,
                };
                movimentar(tx, loja, movimento).await?;
            }
        }
        db::query!(
            tx,
            "UPDATE inventarios SET concluido_em = now(), concluido_por = {usuario_id}, updated_at = now()
             WHERE id = {id}"
        )
        .update()
        .await?;
        Ok(Ok(()))
    })
    .await?;
    match resultado {
        Ok(()) => {}
        Err(None) => laravel::abort!(404),
        Err(Some(erro)) => invalid!(inventario => erro),
    }
    inertia::flash("aviso", "Inventário concluído: saldos ajustados pela contagem.")?;
    Ok(redirect!(inventarios::show, id))
}

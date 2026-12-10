//! Abrir a mesa (H70 CA2): cria a comanda da mesa. Mesa ocupada não abre de novo.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::acesso::{exigir, loja_ativa};
use crate::http::handlers::mesas;
use crate::mesas::exigir_modulo;
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

pub async fn store(usuario: Authenticated<User>, Params(mesa): Params<i64>) -> laravel::Result<Redirect> {
    exigir(usuario.id, Permissao::VendasCriar).await?;
    let loja = loja_ativa()?;
    exigir_modulo(loja).await?;
    // Loja fechada não recebe cliente novo; a mesa já aberta segue até fechar a conta.
    if !em_loja(loja, async |tx| crate::funcionamento::aberta_para_vender(tx).await).await? {
        invalid!(mesa => "Loja fechada. Abra a loja para receber cliente na mesa.");
    }
    let quem = usuario.id as i64;
    let aberta = em_loja(loja, async |tx| {
        let existe = db::query!(tx, "SELECT count(*) FROM mesas WHERE id = {mesa}")
            .scalar::<i64>()
            .await?
            .unwrap_or_default();
        if existe == 0 {
            return Err(laravel::abort(404));
        }
        db::query!(
            tx,
            "INSERT INTO comandas (tenant_id, mesa_id, aberta_por, created_at, updated_at)
             VALUES ({loja}, {mesa}, {quem}, now(), now())"
        )
        .insert()
        .await
    })
    .await;
    match aberta {
        Err(erro) if db::is_unique_violation(&erro) => invalid!(mesa => "A mesa já está ocupada."),
        resultado => resultado?,
    };
    inertia::flash("aviso", "Mesa aberta.")?;
    Ok(redirect!(mesas::index))
}

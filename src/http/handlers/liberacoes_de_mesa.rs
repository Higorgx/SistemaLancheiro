//! Liberar a mesa sem pagamento (revisão da F11): mesa aberta sem nada lançado, com tudo cancelado ou
//! já pago por outro caminho fecha as comandas. Com venda pendente, recusa com o que falta.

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
    let falta = em_loja(loja, async |tx| {
        let falta = db::query!(
            tx,
            "SELECT coalesce(sum(v.total_centavos + v.taxa_servico_centavos - coalesce((SELECT sum(p.valor_centavos) FROM pagamentos p
                                                              WHERE p.venda_id = v.id AND p.revertido_em IS NULL), 0)), 0)::int8
             FROM vendas v JOIN comandas c ON c.id = v.comanda_id
             WHERE c.mesa_id = {mesa} AND c.fechada_em IS NULL AND v.situacao = 'pendente'"
        )
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
        if falta == 0 {
            db::query!(
                tx,
                "UPDATE comandas SET fechada_em = now(), updated_at = now() WHERE mesa_id = {mesa} AND fechada_em IS NULL"
            )
            .update()
            .await?;
        }
        Ok(falta)
    })
    .await?;
    if falta > 0 {
        invalid!(valor_centavos => format!("Falta pagar {}.", crate::vendas::reais(falta)));
    }
    inertia::flash("aviso", "Mesa liberada.")?;
    Ok(redirect!(mesas::index))
}

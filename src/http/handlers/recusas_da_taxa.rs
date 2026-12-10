//! Cliente não aceita a taxa de serviço (H125 CA3): o operador tira a taxa daquela comanda, e pode
//! voltar a cobrar. Com pagamento já feito na comanda, não muda: o que foi pago ficaria acima da conta.

use laravel::auth::Authenticated;
use laravel::db::{self, AnyTransaction};
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::acesso::{exigir, loja_ativa};
use crate::http::handlers::mesas;
use crate::mesas::exigir_modulo;
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

pub async fn store(usuario: Authenticated<User>, Params(comanda): Params<i64>) -> laravel::Result<Redirect> {
    mudar(usuario, comanda, true).await
}

pub async fn destroy(usuario: Authenticated<User>, Params(comanda): Params<i64>) -> laravel::Result<Redirect> {
    mudar(usuario, comanda, false).await
}

async fn mudar(usuario: Authenticated<User>, comanda: i64, recusou: bool) -> laravel::Result<Redirect> {
    exigir(usuario.id, Permissao::VendasCriar).await?;
    let loja = loja_ativa()?;
    exigir_modulo(loja).await?;
    let mudou = em_loja(loja, async |tx| recusar(tx, comanda, recusou).await).await?;
    let Some(mesa) = mudou else {
        invalid!(comanda => "Esta conta já tem pagamento: a taxa só muda antes de receber.");
    };
    inertia::flash(
        "aviso",
        if recusou {
            "Taxa de serviço tirada desta conta."
        } else {
            "Taxa de serviço cobrada de novo."
        },
    )?;
    Ok(redirect!(mesas::show, mesa))
}

/// Devolve a mesa da comanda, ou nada se já houver pagamento. Comanda fechada ou de outra loja: 404.
async fn recusar(tx: &mut AnyTransaction<'_>, comanda: i64, recusou: bool) -> laravel::Result<Option<i64>> {
    let Some(mesa) = db::query!(
        tx,
        "SELECT mesa_id FROM comandas WHERE id = {comanda} AND fechada_em IS NULL FOR UPDATE"
    )
    .scalar::<i64>()
    .await?
    else {
        return Err(laravel::abort(404));
    };
    // O pagamento da mesa trava a venda: travar as vendas aqui faz o pagamento em curso terminar
    // antes, e a conferência abaixo o enxerga.
    db::query!(tx, "SELECT id FROM vendas WHERE comanda_id = {comanda} FOR UPDATE")
        .statement()
        .await?;
    let pago = db::query!(
        tx,
        "SELECT EXISTS (SELECT 1 FROM pagamentos p JOIN vendas v ON v.id = p.venda_id
                        WHERE v.comanda_id = {comanda} AND p.revertido_em IS NULL)"
    )
    .scalar::<bool>()
    .await?
    .unwrap_or(false);
    if pago {
        return Ok(None);
    }
    db::query!(
        tx,
        "UPDATE comandas SET sem_taxa_de_servico = {recusou}, updated_at = now() WHERE id = {comanda}"
    )
    .update()
    .await?;
    db::query!(
        tx,
        "UPDATE vendas v
         SET taxa_servico_centavos = CASE WHEN {recusou} THEN 0
                                          ELSE round(v.total_centavos
                                                     * coalesce(v.taxa_servico_percentual, l.taxa_de_servico_percentual)
                                                     / 100) END,
             updated_at = now()
         FROM configuracoes_loja l
         WHERE v.comanda_id = {comanda} AND v.situacao = 'pendente'"
    )
    .update()
    .await?;
    Ok(Some(mesa))
}

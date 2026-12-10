//! Acerto do entregador (D-126): o pedido entregue e ainda não pago é recebido no caixa aberto
//! deste aparelho, com a forma com que o cliente pagou na porta.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::acesso::loja_ativa;
use crate::http::handlers::entregas;
use crate::http::handlers::retiradas::{Recebimento, opera_qualquer_caixa};
use crate::models::User;
use crate::pagamentos::receber_o_que_falta;
use crate::tenant::em_loja;

pub async fn store(
    usuario: Authenticated<User>,
    Params(venda): Params<i64>,
    Valid(dados): Valid<Recebimento>,
) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    let usuario = usuario.id as i64;
    let qualquer_caixa = opera_qualquer_caixa(loja, usuario).await?;
    let aparelho = dados.aparelho.clone();
    let numero = em_loja(loja, async |tx| {
        let Some(numero) = db::query!(
            tx,
            "SELECT numero FROM vendas
             WHERE id = {venda} AND tipo_de_entrega = 'entrega' AND status_entrega = 'entregue'
               AND situacao = 'pendente'
             FOR UPDATE"
        )
        .scalar::<String>()
        .await?
        else {
            return Err(laravel::abort(404));
        };
        let Some(parte) = dados.parte() else {
            invalid!(forma => "Escolha como o cliente pagou.");
        };
        if let Err(motivo) = receber_o_que_falta(tx, loja, venda, usuario, qualquer_caixa, &aparelho, parte).await? {
            invalid!(forma => motivo);
        }
        Ok(numero)
    })
    .await?;
    inertia::flash("aviso", format!("Pedido {numero} recebido no acerto."))?;
    Ok(redirect!(entregas::index))
}

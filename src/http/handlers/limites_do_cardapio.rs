//! Limites de pedidos do cardápio (H147 CA2, D-60): a loja escolhe, dentro de uma faixa fixa,
//! quantos pedidos por minuto aceita de um mesmo IP e somando todos os clientes.

use laravel::db;
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;

use crate::acesso::{autorizar, loja_ativa};
use crate::http::handlers::cardapio_digital;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[laravel::input]
pub struct Limites {
    #[validate(
        min_value(5).message("Use de 5 a 30 pedidos por minuto."),
        max_value(30).message("Use de 5 a 30 pedidos por minuto.")
    )]
    por_ip: i32,
    #[validate(
        min_value(10).message("Use de 10 a 120 pedidos por minuto."),
        max_value(120).message("Use de 10 a 120 pedidos por minuto.")
    )]
    por_loja: i32,
}

impl ValidatesRequest for Limites {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::Configuracao).await
    }
}

pub async fn update(Valid(limites): Valid<Limites>) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    let (por_ip, por_loja) = (limites.por_ip, limites.por_loja);
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE configuracoes_loja SET pedidos_por_ip_por_minuto = {por_ip},
                    pedidos_por_loja_por_minuto = {por_loja}, updated_at = now()"
        )
        .update()
        .await
    })
    .await?;
    inertia::flash("aviso", "Limites de pedidos salvos.")?;
    Ok(redirect!(cardapio_digital::edit))
}

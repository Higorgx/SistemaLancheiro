//! Ajuste de saldo (H56, RF-13 CA3): o movimento guarda o saldo anterior, a diferença (o saldo novo é
//! a soma), o motivo e o usuário (D-50).

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};

use crate::acesso::{autorizar, loja_ativa};
use crate::estoque::{Movimento, milesimos, movimentar, por_extenso};
use crate::http::handlers::insumos;
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[laravel::input]
pub struct NovoAjuste {
    #[validate(required.message("Informe o saldo novo."))]
    saldo: String,
    #[validate(
        required.message("Informe o motivo do ajuste."),
        max_length(200).message("Use no máximo 200 caracteres.")
    )]
    motivo: String,
}

impl ValidatesRequest for NovoAjuste {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::EstoqueEditar).await
    }
}

pub async fn store(
    usuario: Authenticated<User>,
    Params(insumo): Params<i64>,
    Valid(dados): Valid<NovoAjuste>,
) -> laravel::Result<Redirect> {
    let novo = match milesimos(&dados.saldo) {
        Ok(novo) => novo,
        Err(erro) => invalid!(saldo => erro),
    };
    let (loja, usuario_id, motivo) = (loja_ativa()?, usuario.id as i64, dados.motivo.trim().to_string());
    let resultado = em_loja(loja, async |tx| {
        let atual = db::query!(
            tx,
            "SELECT (saldo * 1000)::bigint, unidade FROM insumos WHERE id = {insumo} FOR UPDATE"
        )
        .select_as::<(i64, String)>()
        .await?;
        let Some((saldo, unidade)) = atual.into_iter().next() else {
            return Ok(Err(None));
        };
        if novo == saldo {
            return Ok(Err(Some(format!("O saldo já é {}.", por_extenso(saldo, &unidade)))));
        }
        let movimento = Movimento {
            insumo,
            tipo: "ajuste",
            quantidade: novo - saldo,
            venda: None,
            auditoria_id: None,
            motivo: Some(&motivo),
            inventario_id: None,
            usuario_id,
        };
        movimentar(tx, loja, movimento).await?;
        Ok(Ok(()))
    })
    .await?;
    match resultado {
        Ok(()) => {}
        Err(None) => laravel::abort!(404),
        Err(Some(erro)) => invalid!(saldo => erro),
    }
    inertia::flash("aviso", "Saldo ajustado.")?;
    Ok(redirect!(insumos::show, insumo))
}

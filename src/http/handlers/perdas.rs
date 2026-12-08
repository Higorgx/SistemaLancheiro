//! Perda de insumo (H56, RF-13 CA2): motivo, quantidade e usuário ficam no movimento. A perda não
//! passa do saldo: saldo errado se corrige com ajuste (D-50).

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
pub struct NovaPerda {
    #[validate(required.message("Informe a quantidade perdida."))]
    quantidade: String,
    #[validate(
        required.message("Informe o motivo da perda."),
        max_length(200).message("Use no máximo 200 caracteres.")
    )]
    motivo: String,
}

impl ValidatesRequest for NovaPerda {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::EstoqueEditar).await
    }
}

pub async fn store(
    usuario: Authenticated<User>,
    Params(insumo): Params<i64>,
    Valid(dados): Valid<NovaPerda>,
) -> laravel::Result<Redirect> {
    let quantidade = match milesimos(&dados.quantidade) {
        Ok(0) => invalid!(quantidade => "A quantidade perdida precisa ser maior que zero."),
        Ok(quantidade) => quantidade,
        Err(erro) => invalid!(quantidade => erro),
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
        if quantidade > saldo {
            return Ok(Err(Some(format!(
                "A perda passa do saldo de {}. Ajuste o saldo antes.",
                por_extenso(saldo, &unidade)
            ))));
        }
        let movimento = Movimento {
            insumo,
            tipo: "perda",
            quantidade: -quantidade,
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
        Err(Some(erro)) => invalid!(quantidade => erro),
    }
    inertia::flash("aviso", "Perda registrada.")?;
    Ok(redirect!(insumos::show, insumo))
}

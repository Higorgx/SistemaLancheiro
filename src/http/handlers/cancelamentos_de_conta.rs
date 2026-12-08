//! Cancelamento de conta (H85, RF-20 CA3): muda o status para `cancelada` com quem, quando e o
//! motivo; as baixas já registradas ficam no histórico. Conta quitada não é cancelada (D-91).

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};

use crate::acesso::{autorizar, loja_ativa};
use crate::http::handlers::contas;
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[laravel::input]
pub struct Cancelamento {
    #[validate(
        required.message("Diga por que a conta foi cancelada."),
        max_length(200).message("Use no máximo 200 caracteres.")
    )]
    motivo: String,
}

impl ValidatesRequest for Cancelamento {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::FinanceiroLancar).await
    }
}

pub async fn store(
    usuario: Authenticated<User>,
    Params(conta): Params<i64>,
    Valid(cancelamento): Valid<Cancelamento>,
) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    let (motivo, usuario_id) = (cancelamento.motivo.trim().to_string(), usuario.id as i64);
    let status = em_loja(loja, async |tx| {
        let status = db::query!(tx, "SELECT status FROM contas WHERE id = {conta} FOR UPDATE")
            .scalar::<String>()
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        if matches!(status.as_str(), "aberta" | "parcial") {
            db::query!(
                tx,
                "UPDATE contas SET status = 'cancelada', cancelada_em = now(), cancelada_por = {usuario_id},
                                   motivo_do_cancelamento = {motivo}, updated_at = now()
                 WHERE id = {conta}"
            )
            .update()
            .await?;
        }
        Ok(status)
    })
    .await?;
    match status.as_str() {
        "quitada" => invalid!(motivo => "Conta quitada não pode ser cancelada."),
        "cancelada" => invalid!(motivo => "Esta conta já está cancelada."),
        _ => {}
    }
    inertia::flash("aviso", "Conta cancelada. As baixas feitas continuam no histórico.")?;
    Ok(redirect!(contas::index))
}

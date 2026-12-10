//! Pagamento por fora (H156): Pix direto ou dinheiro, marcado como manual; dono da plataforma ou financeiro.

use laravel::auth::Authenticated;
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};

use crate::models::User;
use crate::plataforma::{self, Papel, acoes};

fn de_volta(loja: i64, aviso: &str) -> laravel::Result<Redirect> {
    inertia::flash("aviso", aviso.to_string())?;
    Ok(Redirect::to(format!("/plataforma/lojas/{loja}")))
}

#[laravel::input]
pub struct PagamentoPorFora {
    cobranca_id: Option<i64>,
    #[validate(min_value(1).message("Informe o valor recebido."))]
    valor_centavos: i64,
    #[validate(required.message("Diga o motivo."), max_length(300))]
    motivo: String,
}

impl ValidatesRequest for PagamentoPorFora {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        plataforma::autorizar(request, &[Papel::Dono, Papel::Financeiro]).await
    }
}

pub async fn store(
    usuario: Authenticated<User>,
    Params(loja): Params<i64>,
    Valid(dados): Valid<PagamentoPorFora>,
) -> laravel::Result<Redirect> {
    if let Err(motivo) =
        acoes::pagamento_por_fora(usuario.id, loja, dados.cobranca_id, dados.valor_centavos, &dados.motivo).await?
    {
        invalid!(cobranca_id => motivo);
    }
    de_volta(loja, "Pagamento registrado.")
}

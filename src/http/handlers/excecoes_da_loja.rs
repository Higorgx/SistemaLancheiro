//! Exceção por loja com prazo (H152 CA4): o suporte só libera, por até 7 dias; o dono da
//! plataforma libera, bloqueia ou muda o limite pelo prazo que quiser.

use laravel::auth::Authenticated;
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};

use crate::models::User;
use crate::plataforma::funcionalidades::{FUNCIONALIDADES, LIMITES};
use crate::plataforma::planos::{self, Efeito};
use crate::plataforma::{self, Papel};

#[laravel::input]
pub struct NovaExcecao {
    #[validate(required.message("Escolha a funcionalidade."))]
    chave: String,
    #[validate(required, one_of("liga", "desliga", "limite").message("Escolha liberar, bloquear ou limite."))]
    efeito: String,
    #[validate(min_value(0).message("Informe um limite válido."))]
    limite: Option<i64>,
    #[validate(
        min_value(1).message("O prazo vai de 1 a 365 dias."),
        max_value(365).message("O prazo vai de 1 a 365 dias.")
    )]
    dias: i64,
    #[validate(required.message("Diga o motivo."), max_length(300))]
    motivo: String,
}

impl ValidatesRequest for NovaExcecao {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        plataforma::autorizar(request, &[Papel::Dono, Papel::Suporte]).await
    }
}

pub async fn store(
    usuario: Authenticated<User>,
    Params(loja): Params<i64>,
    Valid(dados): Valid<NovaExcecao>,
) -> laravel::Result<Redirect> {
    let papel = plataforma::exigir(usuario.id, &[Papel::Dono, Papel::Suporte]).await?;
    let efeito = match (dados.efeito.as_str(), dados.limite) {
        ("limite", Some(limite)) if LIMITES.iter().any(|(chave, _)| *chave == dados.chave) => Efeito::Limite(limite),
        ("limite", _) => invalid!(limite => "Informe o limite de um item com número."),
        (liga, _) if FUNCIONALIDADES.iter().any(|(chave, _)| *chave == dados.chave) => Efeito::Liga(liga == "liga"),
        _ => invalid!(chave => "Escolha uma funcionalidade da lista."),
    };
    if papel == Papel::Suporte && (!matches!(efeito, Efeito::Liga(true)) || dados.dias > 7) {
        invalid!(dias => "O suporte só libera funcionalidade, por até 7 dias.");
    }
    planos::excecao(usuario.id, loja, &dados.chave, efeito, dados.dias, &dados.motivo).await?;
    inertia::flash("aviso", "Exceção registrada.")?;
    Ok(Redirect::to(format!("/plataforma/lojas/{loja}")))
}

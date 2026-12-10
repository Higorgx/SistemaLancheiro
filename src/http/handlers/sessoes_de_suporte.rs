//! Sessão de suporte (H155 CA1): o suporte ou o dono da plataforma abre pela ficha da loja, com
//! motivo; encerra pela faixa do topo ou deixa terminar sozinha em 30 minutos.

use laravel::auth::Authenticated;
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;

use crate::acesso::SESSAO_LOJA;
use crate::models::User;
use crate::plataforma::suporte::{self, SESSAO_SUPORTE};
use crate::plataforma::{self, Papel};

#[laravel::input]
pub struct NovaSessao {
    #[validate(required.message("Diga o motivo."), max_length(300))]
    motivo: String,
    #[validate(max_length(40))]
    chamado: Option<String>,
}

impl ValidatesRequest for NovaSessao {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        plataforma::autorizar(request, &[Papel::Dono, Papel::Suporte]).await
    }
}

pub async fn store(
    usuario: Authenticated<User>,
    session: Session,
    Params(loja): Params<i64>,
    Valid(dados): Valid<NovaSessao>,
) -> laravel::Result<Redirect> {
    let chamado = dados
        .chamado
        .as_deref()
        .map(str::trim)
        .filter(|chamado| !chamado.is_empty());
    let id = suporte::abrir(usuario.id, loja, dados.motivo.trim(), chamado).await?;
    session.put(SESSAO_SUPORTE, id);
    session.put(SESSAO_LOJA, loja);
    Ok(Redirect::to("/"))
}

pub async fn destroy(usuario: Authenticated<User>, session: Session) -> laravel::Result<Redirect> {
    let Some(id) = session.get::<i64>(SESSAO_SUPORTE) else {
        return Ok(Redirect::to("/plataforma"));
    };
    let loja = suporte::encerrar(id, usuario.id).await?;
    session.forget(SESSAO_SUPORTE);
    session.forget(SESSAO_LOJA);
    inertia::flash("aviso", "Sessão de suporte encerrada.")?;
    Ok(Redirect::to(match loja {
        Some(loja) => format!("/plataforma/lojas/{loja}"),
        None => "/plataforma".to_string(),
    }))
}

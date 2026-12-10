//! Comunicados para as lojas (H158 CA1): o dono da plataforma publica para todas ou por plano, com
//! início e fim, e pode tirar do ar antes.

use laravel::auth::Authenticated;
use laravel::http::Request;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};

use crate::models::User;
use crate::plataforma::comunicados::{self, NovoComunicado};
use crate::plataforma::{self, Papel};

pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    plataforma::exigir(usuario.id, &[Papel::Dono]).await?;
    let comunicados = comunicados::todos().await?;
    let planos: Vec<_> = plataforma::planos::todos()
        .await?
        .into_iter()
        .map(|plano| serde_json::json!({ "id": plano.id, "nome": plano.nome }))
        .collect();
    Ok(inertia::render(
        "Plataforma/Comunicados",
        props! { comunicados, planos },
    ))
}

#[laravel::input]
pub struct DadosDoComunicado {
    #[validate(required.message("Escreva o aviso."), max_length(300))]
    texto: String,
    plano_id: Option<i64>,
    #[validate(required.message("Diga quando começa."))]
    inicio: String,
    #[validate(required.message("Diga quando termina."))]
    fim: String,
}

impl ValidatesRequest for DadosDoComunicado {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        plataforma::autorizar(request, &[Papel::Dono]).await
    }
}

pub async fn store(usuario: Authenticated<User>, Valid(dados): Valid<DadosDoComunicado>) -> laravel::Result<Redirect> {
    let novo = NovoComunicado {
        texto: dados.texto.trim().to_string(),
        plano_id: dados.plano_id,
        inicio: dados.inicio,
        fim: dados.fim,
    };
    if let Err(motivo) = comunicados::publicar(usuario.id, novo).await? {
        invalid!(fim => motivo);
    }
    inertia::flash("aviso", "Comunicado publicado.")?;
    Ok(Redirect::to("/plataforma/comunicados"))
}

pub async fn destroy(usuario: Authenticated<User>, Params(comunicado): Params<i64>) -> laravel::Result<Redirect> {
    plataforma::exigir(usuario.id, &[Papel::Dono]).await?;
    comunicados::encerrar(usuario.id, comunicado).await?;
    inertia::flash("aviso", "Comunicado tirado do ar.")?;
    Ok(Redirect::to("/plataforma/comunicados"))
}

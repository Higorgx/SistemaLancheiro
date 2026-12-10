//! Planos com funcionalidades e limites, e o interruptor geral (H152): só o dono da plataforma.

use laravel::auth::Authenticated;
use laravel::http::Request;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};
use serde_json::json;

use crate::models::User;
use crate::plataforma::funcionalidades::{FUNCIONALIDADES, LIMITES};
use crate::plataforma::planos::{self, DadosDoPlano};
use crate::plataforma::{self, Papel};

#[laravel::input]
pub struct Plano {
    #[validate(required.message("Informe o nome do plano."), max_length(60).message("Use no máximo 60 caracteres."))]
    nome: String,
    #[validate(min_value(0).message("Informe um preço válido."))]
    preco_centavos: i64,
    #[validate(
        min_value(0).message("O teste vai de 0 a 90 dias."),
        max_value(90).message("O teste vai de 0 a 90 dias.")
    )]
    dias_de_teste: i64,
    /// Ausente quando nenhuma caixa é marcada.
    funcionalidades: Option<Vec<String>>,
    #[validate(min_value(1).message("Informe ao menos 1 pessoa, ou deixe em branco para não limitar."))]
    pessoas: Option<i64>,
    ativo: bool,
    #[validate(required.message("Diga o motivo."), max_length(300))]
    motivo: String,
}

impl ValidatesRequest for Plano {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        plataforma::autorizar(request, &[Papel::Dono]).await
    }
}

#[laravel::input]
pub struct Interruptor {
    desligada: bool,
    #[validate(required.message("Diga o motivo."), max_length(300))]
    motivo: String,
}

impl ValidatesRequest for Interruptor {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        plataforma::autorizar(request, &[Papel::Dono]).await
    }
}

pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    plataforma::exigir(usuario.id, &[Papel::Dono]).await?;
    let (planos, desligadas) = (planos::todos().await?, planos::desligadas().await?);
    let catalogo = json!({
        "funcionalidades": FUNCIONALIDADES.map(|(chave, nome)| json!({ "chave": chave, "nome": nome })),
        "limites": LIMITES.map(|(chave, nome)| json!({ "chave": chave, "nome": nome })),
    });
    Ok(inertia::render(
        "Plataforma/Planos",
        props! { planos, desligadas, catalogo },
    ))
}

fn dados(plano: Plano) -> laravel::Result<(DadosDoPlano, String)> {
    let funcionalidades = plano.funcionalidades.unwrap_or_default();
    if funcionalidades
        .iter()
        .any(|chave| !FUNCIONALIDADES.iter().any(|(conhecida, _)| conhecida == chave))
    {
        invalid!(funcionalidades => "Escolha funcionalidades da lista.");
    }
    let dados = DadosDoPlano {
        nome: plano.nome,
        preco_centavos: plano.preco_centavos,
        dias_de_teste: plano.dias_de_teste,
        funcionalidades,
        pessoas: plano.pessoas,
        ativo: plano.ativo,
    };
    Ok((dados, plano.motivo))
}

pub async fn store(usuario: Authenticated<User>, Valid(plano): Valid<Plano>) -> laravel::Result<Redirect> {
    let (dados, motivo) = dados(plano)?;
    if let Err(motivo) = planos::salvar(usuario.id, None, dados, &motivo).await? {
        invalid!(nome => motivo);
    }
    inertia::flash("aviso", "Plano criado.")?;
    Ok(redirect!(index))
}

pub async fn update(
    usuario: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(plano): Valid<Plano>,
) -> laravel::Result<Redirect> {
    let (dados, motivo) = dados(plano)?;
    if let Err(motivo) = planos::salvar(usuario.id, Some(id), dados, &motivo).await? {
        invalid!(nome => motivo);
    }
    inertia::flash("aviso", "Plano salvo. Vale na hora para as lojas dele.")?;
    Ok(redirect!(index))
}

/// Interruptor geral de uma funcionalidade (`PUT /plataforma/interruptores/{chave}`).
pub async fn interruptor(
    usuario: Authenticated<User>,
    Params(chave): Params<String>,
    Valid(dados): Valid<Interruptor>,
) -> laravel::Result<Redirect> {
    if !FUNCIONALIDADES.iter().any(|(conhecida, _)| *conhecida == chave) {
        return Err(laravel::abort(404));
    }
    planos::interruptor(usuario.id, &chave, dados.desligada, &dados.motivo).await?;
    let aviso = if dados.desligada {
        "Desligada para todas as lojas."
    } else {
        "Religada para todas as lojas."
    };
    inertia::flash("aviso", aviso)?;
    Ok(redirect!(index))
}

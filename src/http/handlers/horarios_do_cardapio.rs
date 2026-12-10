//! Horário de funcionamento do cardápio (H120 CA1): os períodos de cada dia da semana. Lista vazia
//! deixa o cardápio sempre aberto.

use laravel::db;
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;

use crate::acesso::{autorizar, loja_ativa};
use crate::funcionamento::Horario;
use crate::http::handlers::cardapio_digital;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[laravel::input]
pub struct Horarios {
    #[validate(max_items(21).message("Use no máximo 3 horários por dia."))]
    horarios: Option<Vec<HorarioNovo>>,
}

#[laravel::input]
pub struct HorarioNovo {
    #[validate(min_value(0).message("Dia inválido."), max_value(6).message("Dia inválido."))]
    dia: i32,
    #[validate(required, regex(r"\A([01][0-9]|2[0-3]):[0-5][0-9]\z").message("Use a hora no formato 18:00."))]
    abre: String,
    #[validate(required, regex(r"\A([01][0-9]|2[0-3]):[0-5][0-9]\z").message("Use a hora no formato 23:00."))]
    fecha: String,
}

impl ValidatesRequest for Horarios {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::ProdutosEditar).await
    }
}

pub async fn update(Valid(dados): Valid<Horarios>) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    let mut horarios: Vec<Horario> = dados
        .horarios
        .unwrap_or_default()
        .into_iter()
        .map(|novo| Horario {
            dia: novo.dia as u8,
            abre: novo.abre,
            fecha: novo.fecha,
        })
        .collect();
    horarios.sort_by(|a, b| (a.dia, &a.abre).cmp(&(b.dia, &b.abre)));
    let horarios = serde_json::to_string(&horarios)?;
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE configuracoes_loja SET horarios = {horarios}::jsonb, updated_at = now()"
        )
        .update()
        .await
    })
    .await?;
    inertia::flash("aviso", "Horário salvo.")?;
    Ok(redirect!(cardapio_digital::edit))
}

//! Tempo de entrega da loja: faixas de deslocamento (ida) por distância e o que fazer além da última.
//! O preparo médio é somado só na hora de estimar (`crate::entrega::estimativa`).

use laravel::db;
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};

use crate::acesso::{autorizar, loja_ativa};
use crate::entrega::{FaixaDeTempo, conferir_faixas};
use crate::http::handlers::configuracao_de_entrega;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[laravel::input]
pub struct Faixa {
    de_km: f64,
    ate_km: f64,
    minimo: i32,
    maximo: i32,
}

#[laravel::input]
pub struct Tempos {
    faixas: Vec<Faixa>,
    alem_do_raio: String,
    #[validate(
        min_value(1).message("Use de 1 a 30 minutos por km."),
        max_value(30).message("Use de 1 a 30 minutos por km.")
    )]
    minutos_por_km_extra: i32,
}

impl ValidatesRequest for Tempos {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::Configuracao).await
    }
}

pub async fn update(Valid(tempos): Valid<Tempos>) -> laravel::Result<Redirect> {
    let faixas: Vec<FaixaDeTempo> = tempos
        .faixas
        .iter()
        .map(|faixa| FaixaDeTempo {
            de_km: faixa.de_km,
            ate_km: faixa.ate_km,
            minimo: faixa.minimo,
            maximo: faixa.maximo,
        })
        .collect();
    if let Err(motivo) = conferir_faixas(&faixas) {
        invalid!(faixas => motivo);
    }
    if !matches!(tempos.alem_do_raio.as_str(), "bloquear" | "acrescentar") {
        invalid!(alem_do_raio => "Escolha bloquear ou acrescentar minutos.");
    }
    let faixas = serde_json::to_string(&faixas)?;
    let (alem, por_km) = (tempos.alem_do_raio, tempos.minutos_por_km_extra);
    em_loja(loja_ativa()?, async |tx| {
        db::query!(
            tx,
            "UPDATE configuracoes_loja SET tempos_de_deslocamento = {faixas}::jsonb, alem_do_raio = {alem},
                    minutos_por_km_extra = {por_km}, updated_at = now()"
        )
        .update()
        .await
    })
    .await?;
    inertia::flash("aviso", "Tempo de entrega salvo.")?;
    Ok(redirect!(configuracao_de_entrega::edit))
}

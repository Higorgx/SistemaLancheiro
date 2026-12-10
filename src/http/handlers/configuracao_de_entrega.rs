//! Delivery da loja (H67, H68, RF-05, RN-06): regra de taxa ativa, taxas por bairro, faixas de
//! distância, coordenadas da loja, tempo estimado e entregadores, numa tela só.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Request;
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};
use serde::Serialize;
use serde_json::json;

use crate::acesso::{autorizar, exigir, loja_ativa};
use crate::entrega::{FaixaDeTempo, PERFIS_DE_TRANSITO, perfil_das_faixas, preparo_medio};
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[derive(Debug, Serialize, db::FromRow)]
struct Configuracao {
    regra_de_entrega: Option<String>,
    taxa_fixa_centavos: i32,
    latitude: Option<f64>,
    longitude: Option<f64>,
    tempo_estimado_minutos: i32,
    pedido_minimo_centavos: i32,
}

#[derive(Debug, Serialize, db::FromRow)]
struct TaxaPorBairro {
    id: i64,
    bairro: String,
    valor_centavos: i32,
}

#[derive(Debug, Serialize, db::FromRow)]
struct FaixaDeDistancia {
    id: i64,
    ate_metros: i32,
    valor_centavos: i32,
}

#[derive(Debug, Serialize, db::FromRow)]
struct Entregador {
    id: i64,
    nome: String,
    telefone: Option<String>,
    ativo: bool,
}

pub async fn edit(usuario: Authenticated<User>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::VendedoresGerenciar).await?;
    let loja = loja_ativa()?;
    let (configuracao, bairros, faixas, entregadores) = em_loja(loja, async |tx| {
        let configuracao = db::query!(
            tx,
            "SELECT regra_de_entrega, taxa_fixa_centavos, latitude::float8 AS latitude,
                    longitude::float8 AS longitude, tempo_estimado_minutos, pedido_minimo_centavos
             FROM configuracoes_loja"
        )
        .select_as::<Configuracao>()
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| laravel::abort(404))?;
        let bairros = db::query!(
            tx,
            "SELECT id, bairro, valor_centavos FROM taxas_por_bairro ORDER BY lower(bairro)"
        )
        .select_as::<TaxaPorBairro>()
        .await?;
        let faixas = db::query!(
            tx,
            "SELECT id, ate_metros, valor_centavos FROM faixas_de_distancia ORDER BY ate_metros"
        )
        .select_as::<FaixaDeDistancia>()
        .await?;
        let entregadores = db::query!(
            tx,
            "SELECT id, nome, telefone, ativo FROM entregadores ORDER BY NOT ativo, lower(nome)"
        )
        .select_as::<Entregador>()
        .await?;
        Ok((configuracao, bairros, faixas, entregadores))
    })
    .await?;
    let tempos = em_loja(loja, async |tx| {
        let (faixas, alem_do_raio, minutos_por_km_extra) = db::query!(
            tx,
            "SELECT tempos_de_deslocamento::text, alem_do_raio, minutos_por_km_extra FROM configuracoes_loja"
        )
        .select_as::<(String, String, i32)>()
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| laravel::abort(404))?;
        let faixas: Vec<FaixaDeTempo> = serde_json::from_str(&faixas)?;
        Ok(json!({
            "perfil": perfil_das_faixas(&faixas),
            "faixas": faixas,
            "alem_do_raio": alem_do_raio,
            "minutos_por_km_extra": minutos_por_km_extra,
            "preparo_medio": preparo_medio(tx).await?,
        }))
    })
    .await?;
    let perfis: Vec<_> = PERFIS_DE_TRANSITO
        .iter()
        .map(|(chave, nome, faixas)| json!({ "chave": chave, "nome": nome, "faixas": faixas }))
        .collect();
    let pode_mudar_regra = exigir(usuario.id, Permissao::Configuracao).await.is_ok();
    Ok(inertia::render(
        "Entrega/Edit",
        json!({
            "configuracao": configuracao,
            "bairros": bairros,
            "faixas": faixas,
            "entregadores": entregadores,
            "tempos": tempos,
            "perfis_de_transito": perfis,
            "pode_mudar_regra": pode_mudar_regra,
        }),
    ))
}

#[laravel::input]
pub struct Regra {
    regra_de_entrega: Option<String>,
    #[validate(min_value(0).message("A taxa não pode ser negativa."))]
    taxa_fixa_centavos: i32,
    latitude: Option<f64>,
    longitude: Option<f64>,
    #[validate(min_value(1).message("Use de 1 a 120 minutos."), max_value(120).message("Use de 1 a 120 minutos."))]
    tempo_estimado_minutos: i32,
    /// Pedido mínimo da entrega (H121); zero é sem mínimo.
    #[serde(default)]
    #[validate(
        min_value(0).message("O pedido mínimo não pode ser negativo."),
        max_value(1_000_000).message("Use no máximo R$ 10.000,00.")
    )]
    pedido_minimo_centavos: i32,
}

impl ValidatesRequest for Regra {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::Configuracao).await
    }
}

/// Só o Proprietário escolhe a regra de taxa, por ser configuração da loja (RN-14).
pub async fn update(Valid(dados): Valid<Regra>) -> laravel::Result<Redirect> {
    let regra = dados.regra_de_entrega.filter(|regra| !regra.is_empty());
    if regra
        .as_deref()
        .is_some_and(|regra| !matches!(regra, "fixa" | "bairro" | "distancia"))
    {
        invalid!(regra_de_entrega => "Escolha fixa, por bairro ou por distância.");
    }
    let (latitude, longitude) = (dados.latitude, dados.longitude);
    if latitude.is_some_and(|valor| !(-90.0..=90.0).contains(&valor)) {
        invalid!(latitude => "Latitude vai de -90 a 90.");
    }
    if longitude.is_some_and(|valor| !(-180.0..=180.0).contains(&valor)) {
        invalid!(longitude => "Longitude vai de -180 a 180.");
    }
    if regra.as_deref() == Some("distancia") && (latitude.is_none() || longitude.is_none()) {
        invalid!(latitude => "Para cobrar por distância, informe a latitude e a longitude da loja.");
    }
    let (fixa, tempo, minimo) = (
        dados.taxa_fixa_centavos,
        dados.tempo_estimado_minutos,
        dados.pedido_minimo_centavos,
    );
    let loja = loja_ativa()?;
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE configuracoes_loja SET regra_de_entrega = {regra}, taxa_fixa_centavos = {fixa},
                    latitude = {latitude}, longitude = {longitude}, tempo_estimado_minutos = {tempo},
                    pedido_minimo_centavos = {minimo}, updated_at = now()"
        )
        .update()
        .await
    })
    .await?;
    inertia::flash("aviso", "Entrega salva.")?;
    Ok(redirect!(edit))
}

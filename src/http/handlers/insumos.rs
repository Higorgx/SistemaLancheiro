//! Insumos da loja (H52, RF-13 CA base, RF-12): nome, unidade, custo médio, saldo e estoque mínimo.
//! Proprietário e Gerente cadastram; quem tem `estoque_ver` (o contador) consulta. Saldo e custo médio
//! nascem zerados e só mudam por movimento (D-46).

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Request;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::{ValidatesRequest, invalid};
use serde::Serialize;

use crate::acesso::{autorizar, exigir, loja_ativa, perfil_na_loja};
use crate::estoque::{UNIDADES, milesimos};
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[derive(Debug, Serialize, db::FromRow)]
pub struct Insumo {
    pub id: i64,
    pub nome: String,
    pub unidade: String,
    /// Custo médio por unidade, arredondado ao centavo para a tela.
    pub custo_medio_centavos: i64,
    pub saldo_milesimos: i64,
    pub minimo_milesimos: i64,
    /// Consumo médio por dia nos últimos 14 dias (H144).
    pub consumo_dia_milesimos: i64,
}

#[derive(Debug, Serialize, db::FromRow)]
pub struct MovimentoDoInsumo {
    pub id: i64,
    pub tipo: String,
    pub quantidade_milesimos: i64,
    pub saldo_anterior_milesimos: i64,
    pub motivo: Option<String>,
    pub venda: Option<String>,
    pub usuario: String,
    pub quando: Timestamp,
}

#[laravel::input]
pub struct DadosDoInsumo {
    #[validate(
        required.message("Informe o nome do insumo."),
        max_length(120).message("Use no máximo 120 caracteres.")
    )]
    nome: String,
    unidade: Option<String>,
    minimo: Option<String>,
}

impl ValidatesRequest for DadosDoInsumo {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::EstoqueEditar).await
    }
}

pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::EstoqueVer).await?;
    let loja = loja_ativa()?;
    let permissoes = perfil_na_loja(loja, usuario.id as i64)
        .await?
        .map(|perfil| perfil.permissoes())
        .unwrap_or_default();
    let pode_editar = permissoes.contains(&Permissao::EstoqueEditar);
    let pode_configurar = permissoes.contains(&Permissao::Configuracao);
    let (insumos, regra) = em_loja(loja, async |tx| {
        let insumos = db::query!(
            tx,
            "SELECT id, nome, unidade, round(custo_medio_centavos)::bigint AS custo_medio_centavos,
                    (saldo * 1000)::bigint AS saldo_milesimos, (minimo * 1000)::bigint AS minimo_milesimos,
                    round(lancheiro_consumo_por_dia(id) * 1000)::bigint AS consumo_dia_milesimos
             FROM insumos ORDER BY lower(nome), id"
        )
        .select_as::<Insumo>()
        .await?;
        let regra = db::query!(tx, "SELECT estoque_insuficiente FROM configuracoes_loja")
            .scalar::<String>()
            .await?;
        Ok((insumos, regra.unwrap_or_else(|| "avisar".to_string())))
    })
    .await?;
    // Alerta de estoque insuficiente (H55 CA3, arquitetura 8.6): a venda baixou além do saldo.
    let insuficientes: Vec<i64> = insumos
        .iter()
        .filter(|insumo| insumo.saldo_milesimos < 0)
        .map(|insumo| insumo.id)
        .collect();
    // Estoque mínimo (H58 CA1): saldo abaixo do mínimo, ainda sem faltar.
    let abaixo_do_minimo: Vec<i64> = insumos
        .iter()
        .filter(|insumo| insumo.saldo_milesimos >= 0 && insumo.saldo_milesimos < insumo.minimo_milesimos)
        .map(|insumo| insumo.id)
        .collect();
    Ok(inertia::render(
        "Insumos/Index",
        props! { insumos, insuficientes, abaixo_do_minimo, regra, pode_editar, pode_configurar },
    ))
}

/// Página do insumo (H56): saldo, perdas, ajustes e os últimos movimentos com quem fez e por quê.
pub async fn show(usuario: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::EstoqueVer).await?;
    let loja = loja_ativa()?;
    let pode_editar = perfil_na_loja(loja, usuario.id as i64)
        .await?
        .is_some_and(|perfil| perfil.permissoes().contains(&Permissao::EstoqueEditar));
    let (insumo, movimentos) = em_loja(loja, async |tx| {
        let insumo = db::query!(
            tx,
            "SELECT id, nome, unidade, round(custo_medio_centavos)::bigint AS custo_medio_centavos,
                    (saldo * 1000)::bigint AS saldo_milesimos, (minimo * 1000)::bigint AS minimo_milesimos,
                    round(lancheiro_consumo_por_dia(id) * 1000)::bigint AS consumo_dia_milesimos
             FROM insumos WHERE id = {id}"
        )
        .select_as::<Insumo>()
        .await?;
        let movimentos = db::query!(
            tx,
            "SELECT m.id, m.tipo, (m.quantidade * 1000)::bigint AS quantidade_milesimos,
                    (m.saldo_anterior * 1000)::bigint AS saldo_anterior_milesimos, m.motivo, v.numero AS venda,
                    u.name AS usuario, m.created_at AS quando
             FROM movimentos_de_estoque m JOIN users u ON u.id = m.usuario_id
             LEFT JOIN vendas v ON v.id = m.venda_id
             WHERE m.insumo_id = {id} ORDER BY m.id DESC LIMIT 50"
        )
        .select_as::<MovimentoDoInsumo>()
        .await?;
        Ok((insumo.into_iter().next(), movimentos))
    })
    .await?;
    let Some(insumo) = insumo else { laravel::abort!(404) };
    Ok(inertia::render(
        "Insumos/Show",
        props! { insumo, movimentos, pode_editar },
    ))
}

fn minimo(dados: &DadosDoInsumo) -> Result<i64, String> {
    match dados.minimo.as_deref().map(str::trim) {
        None | Some("") => Ok(0),
        Some(texto) => milesimos(texto),
    }
}

pub async fn store(Valid(dados): Valid<DadosDoInsumo>) -> laravel::Result<Redirect> {
    let unidade = dados.unidade.as_deref().unwrap_or("").trim().to_string();
    if !UNIDADES.contains(&unidade.as_str()) {
        invalid!(unidade => "Escolha a unidade.");
    }
    let minimo = match minimo(&dados) {
        Ok(minimo) => minimo,
        Err(erro) => invalid!(minimo => erro),
    };
    let nome = dados.nome.trim().to_string();
    let loja = loja_ativa()?;
    let criado = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "INSERT INTO insumos (tenant_id, nome, unidade, minimo, created_at, updated_at)
             VALUES ({loja}, {nome}, {unidade}, {minimo}::numeric / 1000, now(), now())"
        )
        .insert()
        .await
    })
    .await;
    match criado {
        Err(erro) if db::is_unique_violation(&erro) => invalid!(nome => "Já existe um insumo com esse nome."),
        resultado => resultado?,
    };
    inertia::flash("aviso", "Insumo cadastrado.")?;
    Ok(redirect!(index))
}

/// Muda nome e estoque mínimo. A unidade não muda depois de criada: fichas e movimentos já contam nela.
pub async fn update(Params(id): Params<i64>, Valid(dados): Valid<DadosDoInsumo>) -> laravel::Result<Redirect> {
    let minimo = match minimo(&dados) {
        Ok(minimo) => minimo,
        Err(erro) => invalid!(minimo => erro),
    };
    let nome = dados.nome.trim().to_string();
    let loja = loja_ativa()?;
    let alterado = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE insumos SET nome = {nome}, minimo = {minimo}::numeric / 1000, updated_at = now() WHERE id = {id}"
        )
        .update()
        .await
    })
    .await;
    match alterado {
        Err(erro) if db::is_unique_violation(&erro) => invalid!(nome => "Já existe um insumo com esse nome."),
        Ok(0) => laravel::abort!(404),
        resultado => resultado?,
    };
    inertia::flash("aviso", "Insumo salvo.")?;
    Ok(redirect!(index))
}

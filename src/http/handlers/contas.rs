//! Contas a pagar e a receber (H84, RF-20 CA1). Quem tem `financeiro_ver` vê a lista (Proprietário,
//! Gerente e Contador); só quem tem `financeiro_lancar` lança (o Contador só lê). Parcelas lançadas
//! juntas viram uma conta por mês, a partir do primeiro vencimento (D-90).

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Request;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::{ValidatesRequest, invalid};
use serde::Serialize;

use crate::acesso::{autorizar, exigir, loja_ativa, perfil_na_loja};
use crate::financeiro::dividir;
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[derive(Debug, Serialize, db::FromRow)]
pub struct Conta {
    pub id: i64,
    pub tipo: String,
    pub origem: String,
    pub valor_centavos: i64,
    pub vencimento: String,
    pub status: String,
    pub parcela: i16,
    pub parcelas: i16,
}

#[laravel::input]
pub struct NovaConta {
    #[validate(required, one_of("pagar", "receber").message("Escolha a pagar ou a receber."))]
    tipo: String,
    #[validate(
        required.message("Informe a origem da conta."),
        max_length(120).message("Use no máximo 120 caracteres.")
    )]
    origem: String,
    #[validate(
        required.message("Informe o valor."),
        min_value(1).message("O valor precisa ser maior que zero.")
    )]
    valor_centavos: i64,
    #[validate(required.message("Informe o vencimento."), date.message("Informe uma data válida."))]
    vencimento: Date,
    #[validate(
        required.message("Informe o número de parcelas."),
        min_value(1).message("Use de 1 a 60 parcelas."),
        max_value(60).message("Use de 1 a 60 parcelas.")
    )]
    parcelas: i64,
}

impl ValidatesRequest for NovaConta {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::FinanceiroLancar).await
    }
}

pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::FinanceiroVer).await?;
    let loja = loja_ativa()?;
    let pode_lancar = perfil_na_loja(loja, usuario.id as i64)
        .await?
        .is_some_and(|perfil| perfil.permissoes().contains(&Permissao::FinanceiroLancar));
    let contas = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT id, tipo, origem, valor_centavos, vencimento::text AS vencimento, status, parcela, parcelas
             FROM contas ORDER BY vencimento, id"
        )
        .select_as::<Conta>()
        .await
    })
    .await?;
    Ok(inertia::render("Contas/Index", props! { contas, pode_lancar }))
}

pub async fn store(usuario: Authenticated<User>, Valid(nova): Valid<NovaConta>) -> laravel::Result<Redirect> {
    let Some((primeira, demais)) = dividir(nova.valor_centavos, nova.parcelas) else {
        invalid!(valor_centavos => "Cada parcela precisa de pelo menos R$ 0,01.");
    };
    let loja = loja_ativa()?;
    let (tipo, origem, parcelas) = (nova.tipo, nova.origem.trim().to_string(), nova.parcelas);
    let (vencimento, usuario_id) = (nova.vencimento.to_string(), usuario.id as i64);
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "WITH lancamento AS (SELECT gen_random_uuid() AS grupo)
             INSERT INTO contas (tenant_id, tipo, origem, valor_centavos, vencimento, grupo, parcela, parcelas,
                                 usuario_id, created_at, updated_at)
             SELECT {loja}, {tipo}, {origem}, CASE WHEN n = 1 THEN {primeira} ELSE {demais} END,
                    ({vencimento}::date + make_interval(months => n - 1))::date, lancamento.grupo, n, {parcelas},
                    {usuario_id}, now(), now()
             FROM lancamento, generate_series(1, {parcelas}::int) AS n"
        )
        .update()
        .await
    })
    .await?;
    let aviso = if parcelas == 1 {
        "Conta lançada.".to_string()
    } else {
        format!("{parcelas} parcelas lançadas.")
    };
    inertia::flash("aviso", aviso)?;
    Ok(redirect!(index))
}

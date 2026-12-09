//! Mapa de mesas (H70, RF-16 CA1): livre ou ocupada, escrito. Proprietário e Gerente cadastram.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Request;
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};
use serde::Serialize;
use serde_json::json;

use crate::acesso::{autorizar, exigir, loja_ativa};
use crate::mesas::exigir_modulo;
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[derive(Debug, Serialize, db::FromRow)]
struct Mesa {
    id: i64,
    nome: String,
    ocupada: bool,
    /// Soma das vendas da mesa ainda não pagas.
    aberto_centavos: i64,
}

pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::VendasCriar).await?;
    let loja = loja_ativa()?;
    exigir_modulo(loja).await?;
    let mesas = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT m.id, m.nome,
                    EXISTS (SELECT 1 FROM comandas c WHERE c.mesa_id = m.id AND c.fechada_em IS NULL) AS ocupada,
                    coalesce((SELECT sum(v.total_centavos) FROM vendas v JOIN comandas c ON c.id = v.comanda_id
                              WHERE c.mesa_id = m.id AND c.fechada_em IS NULL AND v.situacao = 'pendente'), 0)::int8
                        AS aberto_centavos
             FROM mesas m ORDER BY length(m.nome), m.nome"
        )
        .select_as::<Mesa>()
        .await
    })
    .await?;
    let pode_cadastrar = exigir(usuario.id, Permissao::VendedoresGerenciar).await.is_ok();
    Ok(inertia::render(
        "Mesas/Index",
        json!({ "mesas": mesas, "pode_cadastrar": pode_cadastrar }),
    ))
}

#[laravel::input]
pub struct NovaMesa {
    #[validate(required.message("Informe o nome ou número da mesa."), max_length(20).message("Use no máximo 20 caracteres."))]
    nome: String,
}

impl ValidatesRequest for NovaMesa {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::VendedoresGerenciar).await
    }
}

pub async fn store(Valid(dados): Valid<NovaMesa>) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    exigir_modulo(loja).await?;
    let nome = dados.nome.trim().to_string();
    let gravado = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "INSERT INTO mesas (tenant_id, nome, created_at, updated_at) VALUES ({loja}, {nome}, now(), now())"
        )
        .insert()
        .await
    })
    .await;
    match gravado {
        Err(erro) if db::is_unique_violation(&erro) => invalid!(nome => "Já existe uma mesa com esse nome."),
        resultado => resultado?,
    };
    inertia::flash("aviso", "Mesa cadastrada.")?;
    Ok(redirect!(index))
}

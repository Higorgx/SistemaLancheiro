//! Chamar o garçom e pedir a conta pelo QR da mesa (H122). O cliente chama sem login; um chamado
//! aberto por mesa, para não repetir. A tela Mesas recebe na hora e marca como atendido.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Request;
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};

use crate::acesso::{exigir, loja_ativa};
use crate::cardapio::{loja_publicada, mesa_pelo_codigo};
use crate::events::ChamadoDaMesa;
use crate::http::handlers::mesas;
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[laravel::input]
pub struct Chamado {
    #[validate(required, max_length(64))]
    mesa: String,
    #[validate(required, one_of("garcom", "conta").message("Escolha chamar o garçom ou pedir a conta."))]
    tipo: String,
}

// Cliente sentado, sem login: quem tem o QR da mesa chama; o índice segura a repetição.
impl ValidatesRequest for Chamado {
    async fn authorize(_: &Request) -> laravel::Result<bool> {
        Ok(true)
    }
}

pub async fn store(Params(public_id): Params<String>, Valid(chamado): Valid<Chamado>) -> laravel::Result<Redirect> {
    let loja = loja_publicada(&public_id).await?.ok_or_else(|| laravel::abort(404))?;
    if !crate::acesso::modulos(loja.id).await?.mesa {
        return Err(laravel::abort(404));
    }
    let (codigo, tipo, loja_id) = (chamado.mesa, chamado.tipo, loja.id);
    let chamada = em_loja(loja_id, async |tx| {
        let Some((mesa, nome)) = mesa_pelo_codigo(tx, &codigo).await? else {
            return Ok(Err("Mesa não encontrada. Leia o QR Code da mesa de novo."));
        };
        // Como no pedido pela mesa: só chama quem está sentado, com a mesa aberta pela casa.
        let novo = db::query!(
            tx,
            "INSERT INTO chamados_da_mesa (tenant_id, mesa_id, tipo, created_at, updated_at)
             SELECT {loja_id}, {mesa}, {tipo}, now(), now()
             WHERE EXISTS (SELECT 1 FROM comandas WHERE mesa_id = {mesa} AND fechada_em IS NULL)
             ON CONFLICT DO NOTHING RETURNING id"
        )
        .scalar::<i64>()
        .await?;
        if novo.is_none()
            && !db::query!(
                tx,
                "SELECT EXISTS (SELECT 1 FROM comandas WHERE mesa_id = {mesa} AND fechada_em IS NULL)"
            )
            .scalar::<bool>()
            .await?
            .unwrap_or(false)
        {
            return Ok(Err("Mesa fechada. Peça ao garçom para abrir a mesa."));
        }
        Ok(Ok((nome, novo.is_some())))
    })
    .await?;
    let (nome, novo) = match chamada {
        Ok(chamada) => chamada,
        Err(motivo) => invalid!(mesa => motivo),
    };
    if novo {
        ChamadoDaMesa {
            loja_id,
            mesa: nome,
            tipo,
        }
        .dispatch()
        .await?;
    }
    Ok(Redirect::to(format!("/cardapio/{public_id}?mesa={codigo}")))
}

/// "Atendido" na tela Mesas: o chamado sai e a mesa pode chamar de novo.
pub async fn destroy(usuario: Authenticated<User>, Params(mesa): Params<i64>) -> laravel::Result<Redirect> {
    exigir(usuario.id, Permissao::VendasCriar).await?;
    let loja = loja_ativa()?;
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE chamados_da_mesa SET atendido_em = now(), updated_at = now()
             WHERE mesa_id = {mesa} AND atendido_em IS NULL"
        )
        .update()
        .await
    })
    .await?;
    Ok(redirect!(mesas::index))
}

/// Chamado aberto da mesa, para o cardápio dizer que o garçom já foi chamado.
pub async fn aberto(tx: &mut laravel::db::AnyTransaction<'_>, mesa: i64) -> laravel::Result<Option<String>> {
    db::query!(
        tx,
        "SELECT tipo FROM chamados_da_mesa WHERE mesa_id = {mesa} AND atendido_em IS NULL"
    )
    .scalar::<String>()
    .await
}

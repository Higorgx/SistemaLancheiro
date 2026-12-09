//! Mensagens que os clientes mandaram ao WhatsApp da loja (H96, RF-17 CA7), com o cliente ligado
//! pelo telefone. Só aparecem as do prazo de retenção.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use serde_json::json;

use crate::acesso::{exigir, loja_ativa, modulos};
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::VendasCriar).await?;
    let loja = loja_ativa()?;
    if !modulos(loja).await?.whatsapp {
        return Err(laravel::abort(404));
    }
    let mensagens = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT coalesce(jsonb_agg(jsonb_build_object(
                        'id', m.id, 'telefone', m.telefone, 'texto', m.texto, 'recebida_em', m.recebida_em,
                        'cliente', CASE WHEN c.id IS NULL THEN NULL
                                        ELSE jsonb_build_object('id', c.id, 'nome', c.nome) END)
                    ORDER BY m.recebida_em DESC, m.id DESC), '[]')
             FROM (SELECT * FROM mensagens_whatsapp ORDER BY recebida_em DESC, id DESC LIMIT 200) m
             LEFT JOIN clientes c ON c.id = m.cliente_id"
        )
        .scalar::<serde_json::Value>()
        .await
    })
    .await?;
    Ok(inertia::render("WhatsApp/Mensagens", json!({ "mensagens": mensagens })))
}

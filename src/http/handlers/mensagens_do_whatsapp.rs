//! Mensagens que os clientes mandaram ao WhatsApp da loja (H96, RF-17 CA7), agrupadas em conversas
//! por número (H105), com o cliente ligado pelo telefone. Só aparecem as do prazo de retenção.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page};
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
    // Conversa por número (H105): as últimas 200 mensagens recebidas, com as respostas que a loja
    // enviou ao mesmo número, e o cliente ligado ou com o mesmo telefone no cadastro.
    let conversas = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "WITH recebidas AS (
                 SELECT * FROM mensagens_whatsapp ORDER BY recebida_em DESC, id DESC LIMIT 200
             ),
             conversas AS (
                 SELECT telefone, max(recebida_em) AS ultima_em, count(*) AS recebidas,
                        max(cliente_id) AS cliente_id,
                        (array_agg(nome_do_perfil ORDER BY recebida_em DESC)
                             FILTER (WHERE nome_do_perfil IS NOT NULL))[1] AS nome_do_perfil
                 FROM recebidas GROUP BY telefone
             )
             SELECT coalesce(jsonb_agg(jsonb_build_object(
                        'telefone', c.telefone, 'ultima_em', c.ultima_em, 'recebidas', c.recebidas,
                        'nome_do_perfil', c.nome_do_perfil,
                        'cliente', CASE WHEN cl.id IS NULL THEN NULL
                                        ELSE jsonb_build_object('id', cl.id, 'nome', cl.nome) END,
                        'mensagens', (
                            SELECT jsonb_agg(m ORDER BY m.em, m.id) FROM (
                                SELECT r.id, r.texto, r.recebida_em AS em, 'cliente' AS de
                                FROM recebidas r WHERE r.telefone = c.telefone
                                UNION ALL
                                SELECT -f.id, f.texto, f.enviada_em, 'loja'
                                FROM fila_whatsapp f
                                WHERE f.estado = 'enviada' AND f.telefone = c.telefone
                                  AND f.enviada_em >= (SELECT min(r.recebida_em) FROM recebidas r
                                                       WHERE r.telefone = c.telefone)
                            ) m))
                    ORDER BY c.ultima_em DESC), '[]')
             FROM conversas c
             LEFT JOIN LATERAL (
                 SELECT id, nome FROM clientes
                 WHERE id = c.cliente_id
                    OR (c.cliente_id IS NULL AND anonimizado_em IS NULL
                        AND EXISTS (SELECT 1 FROM unnest(telefone || telefones_extras) t
                                    WHERE length(t) >= 10 AND c.telefone LIKE '%' || t))
                 ORDER BY id = c.cliente_id DESC, id LIMIT 1
             ) cl ON true"
        )
        .scalar::<serde_json::Value>()
        .await
    })
    .await?;
    Ok(inertia::render("WhatsApp/Mensagens", json!({ "conversas": conversas })))
}

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use serde_json::json;

use crate::acesso::{exigir, loja_ativa, perfil_na_loja};
use crate::http::handlers::chave_pix::pix_da_loja;
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

/// O PDV recebe os aparelhos com caixa aberto: só recebe quem está num deles (H38, RF-09). Recebe também
/// a chave Pix da loja, para montar o QR Code no aparelho (H101).
#[derive(Debug, serde::Serialize, db::FromRow)]
struct ClienteDoPdv {
    id: i64,
    nome: String,
    telefone: String,
    #[db(json)]
    telefones_extras: Vec<String>,
    /// Endereços para a entrega lançada no PDV (H69).
    #[db(json)]
    enderecos: serde_json::Value,
}

/// `?whatsapp=ID`: o pedido pendente do WhatsApp a lançar no PDV (H119).
#[laravel::query]
pub struct DoWhatsApp {
    whatsapp: Option<i64>,
}

pub async fn index(usuario: Authenticated<User>, Query(consulta): Query<DoWhatsApp>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::VendasCriar).await?;
    let loja = loja_ativa()?;
    let usuario_id = usuario.id as i64;
    // Vendedor só recebe no caixa que abriu (H40).
    let perfil = perfil_na_loja(loja, usuario_id).await?;
    let qualquer_caixa = perfil.as_ref().is_some_and(|perfil| perfil.opera_qualquer_caixa());
    let pode_cadastrar_pix = perfil.is_some_and(|perfil| perfil.permissoes().contains(&Permissao::PixAlterar));
    // A chave vai inteira para o aparelho montar o QR Code sem internet; o próprio QR a mostra ao
    // cliente (H101, D-38).
    let pix =
        pix_da_loja(loja)
            .await?
            .and_then(|pix| match (pix.modo.as_str(), pix.chave, pix.recebedor, pix.cidade) {
                ("chave", Some(chave), Some(recebedor), Some(cidade)) => {
                    Some(json!({ "chave": chave, "recebedor": recebedor, "cidade": cidade }))
                }
                _ => None,
            });
    let caixas_abertos = em_loja(loja, async |tx| {
        let linhas = db::query!(
            tx,
            "SELECT aparelho FROM caixas
             WHERE fechado_em IS NULL AND ({qualquer_caixa} OR usuario_id = {usuario_id})"
        )
        .select()
        .await?;
        linhas
            .iter()
            .map(|linha| linha.try_get::<String>("aparelho"))
            .collect::<laravel::Result<Vec<_>>>()
    })
    .await?;
    // Documentos que não imprimiram, com "Tentar de novo" (H45, RN-09).
    let impressoes_com_falha = crate::impressao::falhas_da_loja(loja).await?;
    // Clientes para vincular à venda (H49); a lista vai com a página, que o aparelho guarda para
    // vender sem internet.
    let clientes = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT c.id, c.nome, c.telefone, to_jsonb(c.telefones_extras) AS telefones_extras,
                    coalesce((SELECT jsonb_agg(jsonb_build_object('id', e.id, 'bairro', e.bairro, 'resumo',
                                  e.logradouro || ', ' || e.numero || ' - ' || e.bairro) ORDER BY e.id)
                              FROM enderecos_de_cliente e WHERE e.cliente_id = c.id), '[]') AS enderecos
             FROM clientes c WHERE c.anonimizado_em IS NULL ORDER BY c.nome, c.id"
        )
        .select_as::<ClienteDoPdv>()
        .await
    })
    .await?;
    // Com a regra bloquear, a conferência que volta com erro do servidor não deixa vender (D-52).
    let regra_de_estoque = em_loja(loja, async |tx| {
        db::query!(tx, "SELECT estoque_insuficiente FROM configuracoes_loja")
            .scalar::<String>()
            .await
    })
    .await?
    .unwrap_or_else(|| "avisar".to_string());
    // Segredo do caminho sem internet, só para loja com agente pareado: sem servidor, o PDV manda a
    // comanda direto ao agente deste computador (arquitetura 10, H62).
    let agente_local = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT c.segredo_do_agente FROM configuracoes_loja c
             WHERE EXISTS (SELECT 1 FROM agentes_impressao WHERE revogado_em IS NULL)"
        )
        .scalar::<String>()
        .await
    })
    .await?;
    let whatsapp = em_loja(loja, async |tx| crate::whatsapp::modo(tx).await).await? != "desligado";
    // Loja fechada não vende (pedido do usuário). Vai a regra, não o resultado: sem internet, o
    // aparelho confere o horário pelo próprio relógio.
    let abertura = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT jsonb_build_object('modo', abertura, 'aberta_agora', aberta_agora, 'horarios', horarios)
             FROM configuracoes_loja"
        )
        .scalar::<serde_json::Value>()
        .await
    })
    .await?;
    // Regra da taxa de entrega (C-014): o PDV calcula sem internet pela taxa fixa ou pelo bairro.
    let entrega = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT jsonb_build_object(
                 'regra', c.regra_de_entrega, 'taxa_fixa_centavos', c.taxa_fixa_centavos,
                 'bairros', coalesce((SELECT jsonb_agg(jsonb_build_object('bairro', t.bairro,
                                                                          'valor_centavos', t.valor_centavos))
                                      FROM taxas_por_bairro t), '[]'))
             FROM configuracoes_loja c"
        )
        .scalar::<serde_json::Value>()
        .await
    })
    .await?;
    // Os itens vão como chegaram (produto e quantidade); o PDV casa com o catálogo e o operador confere.
    // O cliente vem pelo telefone, com a mesma regra das conversas (H105).
    let pedido_whatsapp = match consulta.whatsapp {
        Some(pedido) => {
            em_loja(loja, async |tx| {
                db::query!(
                    tx,
                    "SELECT jsonb_build_object(
                     'id', p.id, 'telefone', p.telefone, 'estado', p.estado, 'itens', p.itens,
                     'venda', (SELECT numero FROM vendas WHERE id = p.venda_id),
                     'cliente_id', (SELECT c.id FROM clientes c
                                    WHERE c.anonimizado_em IS NULL
                                      AND EXISTS (SELECT 1 FROM unnest(c.telefone || c.telefones_extras) t
                                                  WHERE length(t) >= 10 AND p.telefone LIKE '%' || t)
                                    ORDER BY c.id LIMIT 1))
                 FROM pedidos_whatsapp p WHERE p.id = {pedido} AND p.estado IN ('pendente', 'lancado')"
                )
                .scalar::<serde_json::Value>()
                .await
            })
            .await?
        }
        None => None,
    };
    Ok(inertia::render(
        "PDV/Index",
        props! { caixas_abertos, pix, pode_cadastrar_pix, impressoes_com_falha, clientes, regra_de_estoque, agente_local, whatsapp, entrega, pedido_whatsapp, abertura },
    ))
}

//! Vendas para corrigir (H51, RF-24, UC-09 passo 1): as últimas vendas da loja e, escolhida uma, os
//! itens, os pagamentos e o que já saiu do caixa. Vendedor vê só as próprias vendas, como na
//! reimpressão e no histórico do cliente.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::acesso::{exigir, loja_ativa, perfil_na_loja};
use crate::http::handlers::reimpressoes;
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[derive(Debug, Serialize, db::FromRow)]
pub struct VendaDaLista {
    pub id: i64,
    pub numero: String,
    pub total_centavos: i64,
    pub situacao: String,
    pub vendedor: String,
    pub criada_no_aparelho_em: Timestamp,
    /// Catálogo mudou durante a queda: o que conferir (H61).
    pub revisao: Option<String>,
}

/// Evento do aparelho recusado por permissão (H61 CA3): só Gerente e Proprietário veem.
#[derive(Debug, Serialize, db::FromRow)]
pub struct Conflito {
    pub id: String,
    pub tipo: String,
    pub usuario: String,
    pub aparelho: String,
    pub criado_no_aparelho_em: Timestamp,
    pub motivo: Option<String>,
}

#[derive(Debug, Serialize, db::FromRow)]
pub struct ItemDaVenda {
    pub id: i64,
    pub nome: String,
    pub quantidade: i32,
    pub devolvidos: i32,
    pub preco_centavos: i64,
}

#[derive(Debug, Serialize, db::FromRow)]
pub struct PagamentoDaVenda {
    pub id: i64,
    pub forma: String,
    pub valor_centavos: i64,
    pub desfeito: bool,
}

#[derive(Debug, Serialize, db::FromRow)]
pub struct SaidaDaVenda {
    pub id: i64,
    pub acao: String,
    pub forma: String,
    pub valor_centavos: i64,
}

#[derive(Debug, Serialize)]
pub struct VendaEscolhida {
    #[serde(flatten)]
    pub venda: VendaDaLista,
    pub itens: Vec<ItemDaVenda>,
    pub pagamentos: Vec<PagamentoDaVenda>,
    pub saidas: Vec<SaidaDaVenda>,
}

pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    pagina(usuario, None).await
}

pub async fn show(usuario: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Page> {
    pagina(usuario, Some(id)).await
}

async fn pagina(usuario: Authenticated<User>, escolhida: Option<i64>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::VendasCriar).await?;
    let loja = loja_ativa()?;
    let usuario_id = usuario.id as i64;
    let so_proprias = reimpressoes::so_proprios(loja, usuario_id).await?;
    // Gerente e Proprietário autorizam a própria correção; os outros pedem a um deles na hora (RN-03).
    let autoriza_sozinho = perfil_na_loja(loja, usuario_id)
        .await?
        .is_some_and(|perfil| perfil.opera_qualquer_caixa());
    let (vendas, venda) = em_loja(loja, async |tx| {
        let vendas = db::query!(
            tx,
            "SELECT v.id, v.numero, v.total_centavos, v.situacao, u.name AS vendedor, v.criada_no_aparelho_em,
                    v.revisao
             FROM vendas v JOIN users u ON u.id = v.usuario_id
             WHERE NOT {so_proprias} OR v.usuario_id = {usuario_id}
             ORDER BY v.criada_no_aparelho_em DESC, v.id DESC LIMIT 50"
        )
        .select_as::<VendaDaLista>()
        .await?;
        let Some(id) = escolhida else {
            return Ok((vendas, None));
        };
        let venda = db::query!(
            tx,
            "SELECT v.id, v.numero, v.total_centavos, v.situacao, u.name AS vendedor, v.criada_no_aparelho_em,
                    v.revisao
             FROM vendas v JOIN users u ON u.id = v.usuario_id
             WHERE v.id = {id} AND (NOT {so_proprias} OR v.usuario_id = {usuario_id})"
        )
        .select_as::<VendaDaLista>()
        .await?
        .into_iter()
        .next();
        let Some(venda) = venda else {
            return Ok((vendas, None));
        };
        let itens = db::query!(
            tx,
            "SELECT id, nome, quantidade, devolvidos, preco_centavos FROM itens_da_venda
             WHERE venda_id = {id} ORDER BY ordem, id"
        )
        .select_as::<ItemDaVenda>()
        .await?;
        let pagamentos = db::query!(
            tx,
            "SELECT id, forma, valor_centavos, revertido_em IS NOT NULL AS desfeito FROM pagamentos
             WHERE venda_id = {id} ORDER BY id"
        )
        .select_as::<PagamentoDaVenda>()
        .await?;
        let saidas = db::query!(
            tx,
            "SELECT id, acao, forma, valor_centavos FROM saidas_de_correcao WHERE venda_id = {id} ORDER BY id"
        )
        .select_as::<SaidaDaVenda>()
        .await?;
        Ok((
            vendas,
            Some(VendaEscolhida {
                venda,
                itens,
                pagamentos,
                saidas,
            }),
        ))
    })
    .await?;
    if escolhida.is_some() && venda.is_none() {
        laravel::abort!(404);
    }
    let conflitos = if autoriza_sozinho {
        Some(
            em_loja(loja, async |tx| {
                db::query!(
                    tx,
                    "SELECT e.id::text AS id, e.tipo, u.name AS usuario, e.aparelho, e.criado_no_aparelho_em, e.motivo
                     FROM eventos_sincronizacao e JOIN users u ON u.id = e.usuario_id
                     WHERE e.estado = 'conflito' ORDER BY e.criado_no_aparelho_em DESC LIMIT 50"
                )
                .select_as::<Conflito>()
                .await
            })
            .await?,
        )
    } else {
        None
    };
    Ok(inertia::render(
        "Vendas/Index",
        props! { vendas, venda, autoriza_sozinho, conflitos },
    ))
}

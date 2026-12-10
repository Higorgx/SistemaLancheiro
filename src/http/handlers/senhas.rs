//! Painel de senha na TV (H141): quem espera no balcão vê o pedido sendo preparado e o pronto
//! para retirar. Mesa e entrega não aparecem: ninguém retira esses no balcão.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use serde::Serialize;

use crate::acesso::{exigir, loja_ativa};
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[derive(Debug, Serialize, db::FromRow)]
pub struct Senha {
    numero: String,
    /// Só o primeiro nome: a tela fica à vista de todos.
    nome: Option<String>,
}

/// Quanto tempo o pronto do balcão fica na tela; a retirada fica até o "Retirado" no Caixa (D-125).
const MINUTOS_NA_TELA: i64 = 15;

pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::VendasCriar).await?;
    let loja = loja_ativa()?;
    let minutos = MINUTOS_NA_TELA;
    let (preparando, prontos) = em_loja(loja, async |tx| {
        let preparando = db::query!(
            tx,
            "SELECT v.numero, coalesce(split_part(coalesce(cl.nome, v.nome_do_cliente, v.entrega ->> 'nome'), ' ', 1),
                             'final ' || right(v.celular_do_cliente, 4)) AS nome
             FROM vendas v LEFT JOIN clientes cl ON cl.id = v.cliente_id
             WHERE v.pronta_em IS NULL AND v.comanda_id IS NULL
               AND v.tipo_de_entrega IS DISTINCT FROM 'entrega' AND v.levar_na_mesa IS NULL
               AND v.situacao NOT IN ('cancelada', 'estornada')
             ORDER BY v.criada_no_aparelho_em, v.id"
        )
        .select_as::<Senha>()
        .await?;
        let prontos = db::query!(
            tx,
            "SELECT v.numero, coalesce(split_part(coalesce(cl.nome, v.nome_do_cliente, v.entrega ->> 'nome'), ' ', 1),
                             'final ' || right(v.celular_do_cliente, 4)) AS nome
             FROM vendas v LEFT JOIN clientes cl ON cl.id = v.cliente_id
             WHERE v.comanda_id IS NULL
               AND CASE WHEN v.tipo_de_entrega = 'retirada'
                        THEN v.status_entrega <> 'retirado' AND v.pronta_em > now() - interval '12 hours'
                        ELSE v.pronta_em > now() - make_interval(mins => {minutos}::int) END
               AND v.tipo_de_entrega IS DISTINCT FROM 'entrega' AND v.levar_na_mesa IS NULL
               AND v.situacao NOT IN ('cancelada', 'estornada')
             ORDER BY v.pronta_em DESC, v.id DESC"
        )
        .select_as::<Senha>()
        .await?;
        Ok((preparando, prontos))
    })
    .await?;

    Ok(inertia::render("Senhas/Index", props! { preparando, prontos }))
}

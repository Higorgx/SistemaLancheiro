//! Tela da cozinha (H34, RF-02 CA3, RF-04 CA2): pedidos confirmados que ainda não ficaram prontos,
//! do mais antigo para o mais novo, com itens, opções e observações. Venda cancelada ou estornada
//! continua na fila, com a situação, até a cozinha tirar: some sem aviso seria pior (D-58).

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::time::Timestamp;
use serde::Serialize;

use crate::acesso::{exigir, loja_ativa};
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[derive(Debug, Serialize, db::FromRow)]
pub struct PedidoNaCozinha {
    id: i64,
    numero: String,
    situacao: String,
    criada_no_aparelho_em: Timestamp,
    /// Como o pedido sai (H109 CA3): "balcao", "entrega", "retirada" ou "mesa".
    saida: String,
    /// Quem recebe: a mesa, ou o nome de quem retira ou recebe a entrega.
    para: Option<String>,
    #[db(json)]
    itens: serde_json::Value,
}

pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::VendasCriar).await?;
    let loja = loja_ativa()?;
    let pedidos = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT v.id, v.numero, v.situacao, v.criada_no_aparelho_em,
                    CASE WHEN v.comanda_id IS NOT NULL THEN 'mesa'
                         ELSE coalesce(v.tipo_de_entrega, 'balcao') END AS saida,
                    coalesce((SELECT m.nome FROM comandas c JOIN mesas m ON m.id = c.mesa_id
                              WHERE c.id = v.comanda_id),
                             v.entrega ->> 'nome', cl.nome) AS para,
                    coalesce((SELECT jsonb_agg(jsonb_build_object('nome', i.nome, 'quantidade', i.quantidade,
                                               'observacao', i.observacao, 'opcoes', i.opcoes, 'inclui', i.inclui,
                                               'ingredientes', (SELECT p.ingredientes FROM produtos p
                                                                WHERE p.id = i.produto_id))
                                               ORDER BY i.ordem, i.id)
                              FROM itens_da_venda i WHERE i.venda_id = v.id), '[]') AS itens
             FROM vendas v LEFT JOIN clientes cl ON cl.id = v.cliente_id
             WHERE v.pronta_em IS NULL
             ORDER BY v.criada_no_aparelho_em, v.id"
        )
        .select_as::<PedidoNaCozinha>()
        .await
    })
    .await?;

    Ok(inertia::render("Cozinha/Index", props! { pedidos }))
}

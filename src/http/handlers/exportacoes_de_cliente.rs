//! Exportação dos dados de um cliente em JSON (H50 CA1, RNF-10): só o Proprietário (D-44); a
//! exportação fica registrada na auditoria, sem os dados.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Download;
use laravel::prelude::*;
use serde_json::json;

use crate::acesso::{exigir, loja_ativa};
use crate::http::handlers::clientes::e_proprietario;
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

pub async fn show(usuario: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Download> {
    exigir(usuario.id, Permissao::VendasCriar).await?;
    let loja = loja_ativa()?;
    let usuario_id = usuario.id as i64;
    if !e_proprietario(loja, usuario_id).await? {
        laravel::abort!(403);
    }
    let dados = em_loja(loja, async |tx| {
        let dados = db::query!(
            tx,
            "SELECT jsonb_build_object(
                 'cliente', jsonb_build_object('id', c.id, 'nome', c.nome, 'telefone', c.telefone,
                                               'outros_telefones', to_jsonb(c.telefones_extras),
                                               'documento', c.documento, 'cadastrado_em', c.created_at),
                 'enderecos', coalesce((
                     SELECT jsonb_agg(jsonb_build_object('logradouro', e.logradouro, 'numero', e.numero,
                                                         'bairro', e.bairro, 'cidade', e.cidade,
                                                         'referencia', e.referencia) ORDER BY e.id)
                     FROM enderecos_de_cliente e WHERE e.cliente_id = c.id), '[]'),
                 'compras', coalesce((
                     SELECT jsonb_agg(jsonb_build_object(
                         'numero', v.numero, 'data', v.criada_no_aparelho_em, 'total_centavos', v.total_centavos,
                         'itens', (SELECT coalesce(jsonb_agg(jsonb_build_object('nome', i.nome,
                                                                               'quantidade', i.quantidade,
                                                                               'preco_centavos', i.preco_centavos)
                                                             ORDER BY i.ordem), '[]')
                                   FROM itens_da_venda i WHERE i.venda_id = v.id))
                         ORDER BY v.criada_no_aparelho_em, v.id)
                     FROM vendas v WHERE v.cliente_id = c.id), '[]'))
             FROM clientes c WHERE c.id = {id} AND c.anonimizado_em IS NULL"
        )
        .scalar::<serde_json::Value>()
        .await?;
        if dados.is_some() {
            let motivo = format!("Dados do cliente {id} exportados (LGPD).");
            db::query!(
                tx,
                "INSERT INTO auditorias (tenant_id, acao, usuario_id, autorizador_id, motivo, created_at, updated_at)
                 VALUES ({loja}, 'cliente_dados_exportados', {usuario_id}, {usuario_id}, {motivo}, now(), now())"
            )
            .insert()
            .await?;
        }
        Ok(dados)
    })
    .await?;
    let Some(mut dados) = dados else {
        laravel::abort!(404);
    };
    dados["exportado_em"] = json!(laravel::time::Timestamp::now().to_string());
    Ok(Download::new(
        format!("cliente-{id}.json"),
        serde_json::to_string_pretty(&dados)?,
    ))
}

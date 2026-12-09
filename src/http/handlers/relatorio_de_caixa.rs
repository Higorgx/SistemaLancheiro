//! Relatório de caixa do período (H88, RF-21 CA2, RNF-08): cada fechamento com o conferido, o
//! registrado pelo sistema e a diferença por forma. Quem não vê todas as vendas vê só os próprios.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::acesso::{exigir, loja_ativa, perfil_na_loja};
use crate::models::User;
use crate::permissoes::Permissao;
use crate::relatorios::{Periodo, resolver};
use crate::tenant::em_loja;

#[derive(Debug, Serialize, db::FromRow)]
pub struct Fechamento {
    pub id: i64,
    pub aparelho: String,
    pub operador: String,
    pub aberto_em: String,
    pub fechado_em: String,
    pub valor_inicial_centavos: i64,
    pub justificativa: Option<String>,
    #[db(json)]
    pub formas: Vec<Conferencia>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Conferencia {
    pub forma: String,
    pub registrado_centavos: i64,
    pub conferido_centavos: i64,
    pub diferenca_centavos: i64,
}

pub async fn index(usuario: Authenticated<User>, Query(periodo): Query<Periodo>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::RelatoriosVer).await?;
    let loja = loja_ativa()?;
    let usuario_id = usuario.id as i64;
    let todos = perfil_na_loja(loja, usuario_id)
        .await?
        .is_some_and(|perfil| perfil.permissoes().contains(&Permissao::VendasVerTodas));
    let so_de = (!todos).then_some(usuario_id);
    let (de, ate, fechamentos) = em_loja(loja, async |tx| {
        let (de, ate) = resolver(tx, &periodo).await?;
        let fechamentos = db::query!(
            tx,
            "SELECT c.id, c.aparelho, u.name AS operador,
                    to_char(c.aberto_em AT TIME ZONE 'America/Sao_Paulo', 'YYYY-MM-DD HH24:MI') AS aberto_em,
                    to_char(c.fechado_em AT TIME ZONE 'America/Sao_Paulo', 'YYYY-MM-DD HH24:MI') AS fechado_em,
                    c.valor_inicial_centavos, c.justificativa,
                    coalesce((SELECT json_agg(json_build_object(
                                  'forma', f.forma, 'registrado_centavos', f.registrado_centavos,
                                  'conferido_centavos', f.conferido_centavos,
                                  'diferenca_centavos', f.diferenca_centavos) ORDER BY f.forma)
                              FROM conferencias_do_caixa f WHERE f.caixa_id = c.id), '[]') AS formas
             FROM caixas c JOIN users u ON u.id = c.usuario_id
             WHERE c.fechado_em IS NOT NULL
               AND (c.fechado_em AT TIME ZONE 'America/Sao_Paulo')::date BETWEEN {de}::date AND {ate}::date
               AND ({so_de}::bigint IS NULL OR c.usuario_id = {so_de})
             ORDER BY c.fechado_em DESC, c.id DESC"
        )
        .select_as::<Fechamento>()
        .await?;
        Ok((de, ate, fechamentos))
    })
    .await?;
    Ok(inertia::render(
        "Relatorios/Caixa",
        json!({ "periodo": { "de": de, "ate": ate }, "so_os_meus": !todos, "fechamentos": fechamentos }),
    ))
}

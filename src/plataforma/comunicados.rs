//! Comunicados da plataforma para as lojas (H158, D-114): para todas ou para as de um plano, com
//! início e fim, publicados pelo dono da plataforma e mostrados como faixa na retaguarda.

use laravel::db;
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::auditar;
use crate::tenant::na_plataforma;

#[derive(Debug, Serialize, db::FromRow)]
pub struct Comunicado {
    pub id: i64,
    pub texto: String,
    pub plano: Option<String>,
    pub inicio: String,
    pub fim: String,
    pub situacao: String,
}

/// Todos, os vigentes e agendados primeiro.
pub async fn todos() -> laravel::Result<Vec<Comunicado>> {
    na_plataforma(async |tx| {
        db::query!(
            tx,
            "SELECT c.id, c.texto, p.nome AS plano,
                    to_char(c.inicio AT TIME ZONE 'America/Sao_Paulo', 'DD/MM/YYYY HH24:MI') AS inicio,
                    to_char(c.fim AT TIME ZONE 'America/Sao_Paulo', 'DD/MM/YYYY HH24:MI') AS fim,
                    CASE WHEN c.fim <= now() THEN 'encerrado' WHEN c.inicio > now() THEN 'agendado'
                         ELSE 'no_ar' END AS situacao
             FROM comunicados c LEFT JOIN planos p ON p.id = c.plano_id
             ORDER BY c.fim <= now(), c.inicio DESC
             LIMIT 100"
        )
        .select_as::<Comunicado>()
        .await
    })
    .await
}

pub struct NovoComunicado {
    pub texto: String,
    pub plano_id: Option<i64>,
    /// Data e hora em São Paulo, `AAAA-MM-DDTHH:MM`, como o campo da tela manda.
    pub inicio: String,
    pub fim: String,
}

pub async fn publicar(autor: u64, novo: NovoComunicado) -> laravel::Result<Result<(), String>> {
    let usuario = autor as i64;
    let NovoComunicado {
        texto,
        plano_id,
        inicio,
        fim,
    } = novo;
    na_plataforma(async |tx| {
        let valido = db::query!(
            tx,
            "SELECT ({fim}::timestamp > {inicio}::timestamp)
                    AND ({fim}::timestamp AT TIME ZONE 'America/Sao_Paulo') > now()"
        )
        .scalar::<bool>()
        .await?
        .unwrap_or(false);
        if !valido {
            return Ok(Err("O fim precisa ser depois do início e ainda no futuro.".to_string()));
        }
        let id = db::query!(
            tx,
            "INSERT INTO comunicados (texto, plano_id, inicio, fim, usuario_id)
             VALUES ({texto}, {plano_id}, {inicio}::timestamp AT TIME ZONE 'America/Sao_Paulo',
                     {fim}::timestamp AT TIME ZONE 'America/Sao_Paulo', {usuario})
             RETURNING id"
        )
        .scalar::<i64>()
        .await?;
        let detalhes = json!({ "comunicado": id, "plano": plano_id, "inicio": inicio, "fim": fim });
        auditar(tx, autor, "comunicado_publicar", None, &texto, detalhes).await?;
        Ok(Ok(()))
    })
    .await
}

/// Tira do ar antes do fim marcado.
pub async fn encerrar(autor: u64, id: i64) -> laravel::Result<()> {
    na_plataforma(async |tx| {
        let texto = db::query!(
            tx,
            "UPDATE comunicados SET fim = now() WHERE id = {id} AND fim > now() RETURNING texto"
        )
        .scalar::<String>()
        .await?;
        if let Some(texto) = texto {
            auditar(
                tx,
                autor,
                "comunicado_encerrar",
                None,
                &texto,
                json!({ "comunicado": id }),
            )
            .await?;
        }
        Ok(())
    })
    .await
}

#[derive(Debug, Serialize, Deserialize, db::FromRow)]
pub struct AvisoParaALoja {
    pub id: i64,
    pub texto: String,
}

/// Comunicados no ar para a loja: os de todas as lojas e os do plano dela.
pub async fn da_loja(loja: i64) -> laravel::Result<Vec<AvisoParaALoja>> {
    na_plataforma(async |tx| {
        db::query!(
            tx,
            "SELECT c.id, c.texto FROM comunicados c
             WHERE c.inicio <= now() AND c.fim > now()
               AND (c.plano_id IS NULL OR c.plano_id = (SELECT plano_id FROM assinaturas WHERE loja_id = {loja}))
             ORDER BY c.inicio DESC"
        )
        .select_as::<AvisoParaALoja>()
        .await
    })
    .await
}

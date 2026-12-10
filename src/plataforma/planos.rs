//! Planos, interruptor geral e exceções por loja (H152, D-107). Toda mudança vai para a auditoria
//! da plataforma com o motivo.

use laravel::db;
use serde::Serialize;
use serde_json::{Value, json};

use super::auditar;
use crate::tenant::na_plataforma;

#[derive(Debug, Serialize, db::FromRow)]
pub struct Plano {
    pub id: i64,
    pub nome: String,
    pub preco_centavos: i64,
    pub dias_de_teste: i64,
    #[db(json)]
    pub funcionalidades: Vec<String>,
    #[db(json)]
    pub limites: Value,
    pub do_teste: bool,
    pub ativo: bool,
    pub lojas: i64,
}

pub async fn todos() -> laravel::Result<Vec<Plano>> {
    na_plataforma(async |tx| {
        db::query!(
            tx,
            "SELECT p.id, p.nome, p.preco_centavos::bigint, p.dias_de_teste::bigint, p.funcionalidades, p.limites,
                    p.do_teste, p.ativo,
                    (SELECT count(*) FROM assinaturas a WHERE a.plano_id = p.id) AS lojas
             FROM planos p ORDER BY p.ativo DESC, p.preco_centavos, p.id"
        )
        .select_as::<Plano>()
        .await
    })
    .await
}

/// Dados do plano como a tela manda; `pessoas` vazio é sem limite.
pub struct DadosDoPlano {
    pub nome: String,
    pub preco_centavos: i64,
    pub dias_de_teste: i64,
    pub funcionalidades: Vec<String>,
    pub pessoas: Option<i64>,
    pub ativo: bool,
}

/// Cria (sem `id`) ou altera um plano. Nome repetido volta como motivo.
pub async fn salvar(
    autor: u64,
    id: Option<i64>,
    dados: DadosDoPlano,
    motivo: &str,
) -> laravel::Result<Result<(), String>> {
    let funcionalidades = serde_json::to_string(&dados.funcionalidades)?;
    let limites = match dados.pessoas {
        Some(pessoas) => json!({ "pessoas": pessoas }),
        None => json!({}),
    }
    .to_string();
    let (nome, preco, dias, ativo) = (
        dados.nome.trim().to_string(),
        dados.preco_centavos,
        dados.dias_de_teste,
        dados.ativo,
    );
    na_plataforma(async |tx| {
        let repetido = db::query!(
            tx,
            "SELECT EXISTS (SELECT 1 FROM planos WHERE lower(nome) = lower({nome}) AND id IS DISTINCT FROM {id})"
        )
        .scalar::<bool>()
        .await?
        .unwrap_or(false);
        if repetido {
            return Ok(Err("Já existe um plano com este nome.".to_string()));
        }
        let plano = match id {
            None => {
                db::query!(
                    tx,
                    "INSERT INTO planos (nome, preco_centavos, dias_de_teste, funcionalidades, limites, ativo)
                 VALUES ({nome}, {preco}, {dias}, {funcionalidades}::jsonb, {limites}::jsonb, {ativo})
                 RETURNING id"
                )
                .scalar::<i64>()
                .await?
            }
            Some(id) => {
                db::query!(
                    tx,
                    "UPDATE planos SET nome = {nome}, preco_centavos = {preco}, dias_de_teste = {dias},
                     funcionalidades = {funcionalidades}::jsonb, limites = {limites}::jsonb, ativo = {ativo},
                     updated_at = now()
                 WHERE id = {id} RETURNING id"
                )
                .scalar::<i64>()
                .await?
            }
        };
        let Some(plano) = plano else {
            return Err(laravel::abort(404));
        };
        let acao = if id.is_some() { "plano_alterar" } else { "plano_criar" };
        let detalhes = json!({
            "plano_id": plano, "nome": nome, "preco_centavos": preco, "dias_de_teste": dias,
            "funcionalidades": dados.funcionalidades, "pessoas": dados.pessoas, "ativo": ativo,
        });
        auditar(tx, autor, acao, None, motivo, detalhes).await?;
        Ok(Ok(()))
    })
    .await
}

#[derive(Debug, Serialize, db::FromRow)]
pub struct Desligada {
    pub chave: String,
    pub motivo: String,
    pub desde: String,
}

pub async fn desligadas() -> laravel::Result<Vec<Desligada>> {
    na_plataforma(async |tx| {
        db::query!(
            tx,
            "SELECT chave, motivo, to_char(created_at AT TIME ZONE 'America/Sao_Paulo', 'DD/MM/YYYY HH24:MI') AS desde
             FROM funcionalidades_desligadas ORDER BY chave"
        )
        .select_as::<Desligada>()
        .await
    })
    .await
}

/// Interruptor geral: desliga ou religa a funcionalidade para todas as lojas.
pub async fn interruptor(autor: u64, chave: &str, desligar: bool, motivo: &str) -> laravel::Result<()> {
    let autor_id = autor as i64;
    na_plataforma(async |tx| {
        if desligar {
            db::query!(
                tx,
                "INSERT INTO funcionalidades_desligadas (chave, motivo, usuario_id) VALUES ({chave}, {motivo}, {autor_id})
                 ON CONFLICT (chave) DO NOTHING"
            )
            .statement()
            .await?;
        } else {
            db::query!(tx, "DELETE FROM funcionalidades_desligadas WHERE chave = {chave}")
                .statement()
                .await?;
        }
        let acao = if desligar { "funcionalidade_desligar" } else { "funcionalidade_religar" };
        auditar(tx, autor, acao, None, motivo, json!({ "chave": chave })).await
    })
    .await
}

/// O que a exceção faz: libera, bloqueia ou muda o limite.
pub enum Efeito {
    Liga(bool),
    Limite(i64),
}

#[derive(Debug, Serialize, db::FromRow)]
pub struct ExcecaoVigente {
    pub id: i64,
    pub chave: String,
    pub liga: Option<bool>,
    pub limite: Option<i64>,
    pub motivo: String,
    pub pessoa: String,
    pub ate: String,
}

pub async fn excecoes(loja: i64) -> laravel::Result<Vec<ExcecaoVigente>> {
    na_plataforma(async |tx| {
        db::query!(
            tx,
            "SELECT e.id, e.chave, e.liga, e.limite::bigint, e.motivo, u.name AS pessoa,
                    to_char(e.valida_ate AT TIME ZONE 'America/Sao_Paulo', 'DD/MM/YYYY HH24:MI') AS ate
             FROM excecoes_da_loja e JOIN users u ON u.id = e.usuario_id
             WHERE e.loja_id = {loja} AND e.valida_ate > now()
             ORDER BY e.created_at DESC, e.id DESC"
        )
        .select_as::<ExcecaoVigente>()
        .await
    })
    .await
}

/// Exceção da loja com prazo (H152 CA4): motivo, autor e fim ficam guardados.
pub async fn excecao(
    autor: u64,
    loja: i64,
    chave: &str,
    efeito: Efeito,
    dias: i64,
    motivo: &str,
) -> laravel::Result<()> {
    let (liga, limite) = match efeito {
        Efeito::Liga(liga) => (Some(liga), None),
        Efeito::Limite(limite) => (None, Some(limite)),
    };
    let autor_id = autor as i64;
    na_plataforma(async |tx| {
        let existe = db::query!(tx, "SELECT EXISTS (SELECT 1 FROM lojas WHERE id = {loja})")
            .scalar::<bool>()
            .await?
            .unwrap_or(false);
        if !existe {
            return Err(laravel::abort(404));
        }
        db::query!(
            tx,
            "INSERT INTO excecoes_da_loja (loja_id, chave, liga, limite, motivo, usuario_id, valida_ate)
             VALUES ({loja}, {chave}, {liga}, {limite}, {motivo}, {autor_id}, now() + make_interval(days => {dias}::int))"
        )
        .statement()
        .await?;
        let detalhes = json!({ "chave": chave, "liga": liga, "limite": limite, "dias": dias });
        auditar(tx, autor, "excecao_criar", Some(loja), motivo, detalhes).await
    })
    .await
}

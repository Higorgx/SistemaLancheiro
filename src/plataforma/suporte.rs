//! Sessão de suporte auditada (H155, D-111). A pessoa da equipe continua sendo ela mesma: vê a
//! loja só para ler, por 30 minutos, com motivo, e tudo fica na auditoria da plataforma e na da loja.

use laravel::db;
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::{auditar, avisar_a_loja};
use crate::acesso::LojaResumo;
use crate::tenant::na_plataforma;

/// Chave da sessão HTTP com o id da sessão de suporte.
pub const SESSAO_SUPORTE: &str = "suporte_id";
const CONTEXTO_SUPORTE: &str = "suporte";
const MINUTOS: i32 = 30;

/// Telas com dado de cliente final, segredo da loja ou valor da assinatura: fechadas na sessão de
/// suporte, em vez de mascarar campo a campo. O PDV e a sincronização levam a lista de clientes e o
/// segredo do agente; a tela do WhatsApp mostra telefones e o segredo do webhook.
pub const SEM_DADO_DE_CLIENTE: [&str; 7] = [
    "/clientes",
    "/whatsapp",
    "/entregas",
    "/relatorios/exportacoes",
    "/pdv",
    "/sync/",
    "/assinatura",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuporteNaLoja {
    pub id: i64,
    pub usuario_id: i64,
    pub loja: LojaResumo,
    pub motivo: String,
    /// Hora de fim, em São Paulo, para a faixa.
    pub ate: String,
}

/// Abre a sessão e registra nos dois lados. Devolve o id para guardar na sessão HTTP.
pub async fn abrir(autor: u64, loja: i64, motivo: &str, chamado: Option<&str>) -> laravel::Result<i64> {
    let usuario = autor as i64;
    let id = na_plataforma(async |tx| {
        let id = db::query!(
            tx,
            "INSERT INTO sessoes_de_suporte (usuario_id, loja_id, motivo, chamado, ate)
             SELECT {usuario}, id, {motivo}, {chamado}, now() + make_interval(mins => {MINUTOS})
             FROM lojas WHERE id = {loja}
             RETURNING id"
        )
        .scalar::<i64>()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
        auditar(
            tx,
            autor,
            "suporte_abrir",
            Some(loja),
            motivo,
            json!({ "sessao": id, "chamado": chamado }),
        )
        .await?;
        Ok(id)
    })
    .await?;
    let para_o_dono = format!("Suporte do Lancheiro acessou a loja para ler: {motivo}");
    avisar_a_loja(loja, autor, "suporte_acesso", &para_o_dono).await?;
    Ok(id)
}

/// Sessão ainda valendo para esta pessoa; nada quando acabou o prazo, foi encerrada ou é de outra.
pub async fn vigente(id: i64, usuario: u64) -> laravel::Result<Option<SuporteNaLoja>> {
    let usuario = usuario as i64;
    na_plataforma(async |tx| {
        let Some((id, usuario_id, loja, motivo, ate)) = db::query!(
            tx,
            "SELECT id, usuario_id, loja_id, motivo, to_char(ate AT TIME ZONE 'America/Sao_Paulo', 'HH24:MI')
             FROM sessoes_de_suporte s
             WHERE id = {id} AND usuario_id = {usuario} AND encerrada_em IS NULL AND ate > now()
               AND EXISTS (SELECT 1 FROM administradores_da_plataforma a
                           WHERE a.usuario_id = s.usuario_id AND a.ativo AND a.papel IN ('dono', 'suporte'))"
        )
        .select_as::<(i64, i64, i64, String, String)>()
        .await?
        .pop() else {
            return Ok(None);
        };
        let loja = db::query!(tx, "SELECT id, nome, public_id FROM lojas WHERE id = {loja}")
            .select_as::<LojaResumo>()
            .await?
            .pop()
            .ok_or_else(|| laravel::abort(404))?;
        Ok(Some(SuporteNaLoja {
            id,
            usuario_id,
            loja,
            motivo,
            ate,
        }))
    })
    .await
}

pub async fn encerrar(id: i64, usuario: u64) -> laravel::Result<Option<i64>> {
    let usuario = usuario as i64;
    na_plataforma(async |tx| {
        db::query!(
            tx,
            "UPDATE sessoes_de_suporte SET encerrada_em = now()
             WHERE id = {id} AND usuario_id = {usuario} AND encerrada_em IS NULL
             RETURNING loja_id"
        )
        .scalar::<i64>()
        .await
    })
    .await
}

/// Tela vista na sessão, para a auditoria da plataforma (cada tela, não cada clique).
pub async fn registrar_tela(suporte: &SuporteNaLoja, caminho: &str) -> laravel::Result<()> {
    let detalhes = json!({ "sessao": suporte.id, "tela": caminho });
    na_plataforma(async |tx| {
        auditar(
            tx,
            suporte.usuario_id as u64,
            "suporte_tela",
            Some(suporte.loja.id),
            &suporte.motivo,
            detalhes,
        )
        .await
    })
    .await
}

/// Marca a requisição como de suporte; `acesso::perfil_na_loja` e o topo da tela leem daqui.
pub fn definir(suporte: &SuporteNaLoja) {
    laravel::context::add_hidden(CONTEXTO_SUPORTE, suporte);
}

pub fn atual() -> Option<SuporteNaLoja> {
    laravel::context::get_hidden::<SuporteNaLoja>(CONTEXTO_SUPORTE)
}

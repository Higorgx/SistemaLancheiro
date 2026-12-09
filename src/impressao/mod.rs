//! Fila de impressão no servidor e tipos compartilhados com o agente local (D-08, D-12).

pub mod agente;
pub mod escpos;

use laravel::db;
use laravel::model::{create, model};
use laravel::str::{self, Uuid};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::tenant::em_loja;

/// Documento como o agente recebe, pelo servidor ou pelo caminho local.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DocumentoParaImprimir {
    pub id: Uuid,
    pub tipo: String,
    pub conteudo: String,
    /// Impressora do documento (a da estação ou a do ponto), no formato de `LANCHEIRO_SAIDA` do
    /// agente. Sem ela, o agente usa a saída padrão dele.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub saida: Option<String>,
}

/// Saída do agente para a impressora cadastrada: rede vira `tcp://IP:9100` (a porta RAW padrão,
/// quando o endereço não traz outra); USB é o caminho do dispositivo.
pub fn saida_da_impressora(conexao: &str, endereco: &str) -> String {
    match conexao {
        "rede" if endereco.contains(':') => format!("tcp://{endereco}"),
        "rede" => format!("tcp://{endereco}:9100"),
        _ => endereco.to_string(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum Resultado {
    Impresso,
    Falha,
}

/// Resultado que o agente devolve ao servidor. Quem pode enviar é decidido pelo token do agente
/// no handler, não pela sessão.
#[laravel::input]
#[validate(anyone)]
#[derive(Serialize)]
pub struct ResultadoImpressao {
    pub resultado: Resultado,
    #[validate(required_if(resultado, "falha"), max_length(500))]
    pub motivo: Option<String>,
}

#[model(table = "documentos_impressao")]
pub struct DocumentoImpressao {
    pub id: Uuid,
    pub tenant_id: i64,
    pub tipo: String,
    pub conteudo: String,
    /// Quem gerou o documento (H46); documento do sistema fica sem dono.
    pub usuario_id: Option<i64>,
    #[default]
    pub estado: String,
    #[default]
    pub tentativas: i32,
    pub ultimo_erro: Option<String>,
    pub impresso_em: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model(table = "agentes_impressao")]
pub struct AgenteImpressao {
    pub id: i64,
    pub tenant_id: i64,
    pub nome: String,
    #[serde(skip)]
    pub segredo_hash: String,
    pub ultimo_contato_em: Option<Timestamp>,
    pub revogado_em: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// Ponto que imprime cada tipo de documento (H41 CA2, RF-06, RF-18). O cupom fiscal sai na térmica
/// não fiscal do caixa, como os outros documentos do caixa.
pub fn ponto_do_documento(tipo: &str) -> Option<&'static str> {
    match tipo {
        "cupom_fiscal" | "pagamento" | "fechamento" | "sangria" | "suprimento" | "pix" => Some("caixa"),
        "ficha" | "retirada" | "pre_conta" => Some("balcao"),
        "comanda_cozinha" => Some("cozinha"),
        _ => None,
    }
}

/// Documentos que a loja liga ou desliga por ponto (H42): caixa e balcão. A comanda da cozinha e o
/// Pix pedido pelo operador sempre saem.
pub const DOCUMENTOS_ATIVAVEIS: [&str; 8] = [
    "cupom_fiscal",
    "pagamento",
    "fechamento",
    "sangria",
    "suprimento",
    "ficha",
    "retirada",
    "pre_conta",
];

/// Documentos que ainda não têm quem os gere (C-010, H42 parcial): aparecem desativados na tela,
/// com a etapa em que chegam, e não podem ser ligados.
pub const DOCUMENTOS_FUTUROS: [(&str, &str); 1] = [("cupom_fiscal", "Chega na Fase 13, com a nota fiscal (NFC-e).")];

/// Em qual etapa o documento passa a ser gerado, se ainda não é.
pub fn quando_chega(documento: &str) -> Option<&'static str> {
    DOCUMENTOS_FUTUROS
        .iter()
        .find(|(futuro, _)| *futuro == documento)
        .map(|(_, quando)| *quando)
}

/// Gera o documento na fila só se ele estiver ativo no ponto dele (H42 CA3). Devolve se gerou.
pub async fn gerar_se_ativo(
    tx: &mut db::AnyTransaction<'_>,
    loja: i64,
    tipo: &str,
    conteudo: &str,
    usuario_id: i64,
) -> laravel::Result<bool> {
    let ativo = db::query!(
        tx,
        "SELECT EXISTS (SELECT 1 FROM documentos_ativos WHERE documento = {tipo})"
    )
    .scalar::<bool>()
    .await?
    .unwrap_or(false);
    if ativo {
        db::query!(
            tx,
            "INSERT INTO documentos_impressao (tenant_id, tipo, conteudo, usuario_id, created_at, updated_at)
             VALUES ({loja}, {tipo}, {conteudo}, {usuario_id}, now(), now())"
        )
        .insert()
        .await?;
    }
    Ok(ativo)
}

/// Impressora (id, nome, largura) do ponto que imprime o documento; `None` se o ponto não tem impressora.
pub async fn impressora_do_documento(
    tx: &mut db::AnyTransaction<'_>,
    tipo: &str,
) -> laravel::Result<Option<(i64, String, i16)>> {
    let Some(ponto) = ponto_do_documento(tipo) else {
        return Ok(None);
    };
    Ok(db::query!(
        tx,
        "SELECT i.id, i.nome, i.largura_mm FROM pontos_de_impressao p
         JOIN impressoras i ON i.id = p.impressora_id WHERE p.ponto = {ponto}"
    )
    .select_as::<(i64, String, i16)>()
    .await?
    .into_iter()
    .next())
}

/// Impressora (id, nome, largura) de uma estação da cozinha; `None` se ela ainda não tem impressora.
pub async fn impressora_da_estacao(
    tx: &mut db::AnyTransaction<'_>,
    estacao: i64,
) -> laravel::Result<Option<(i64, String, i16)>> {
    Ok(db::query!(
        tx,
        "SELECT i.id, i.nome, i.largura_mm FROM estacoes e
         JOIN impressoras i ON i.id = e.impressora_id WHERE e.id = {estacao}"
    )
    .select_as::<(i64, String, i16)>()
    .await?
    .into_iter()
    .next())
}

/// Põe um documento na fila da loja, no estado `pendente` (RN-09: nada se perde se a impressora falhar).
pub async fn enfileirar(
    loja: i64,
    tipo: &str,
    conteudo: &str,
    usuario_id: Option<i64>,
) -> laravel::Result<DocumentoImpressao> {
    em_loja(loja, async |_| {
        create!(DocumentoImpressao {
            tenant_id: loja,
            tipo: tipo,
            conteudo: conteudo,
            usuario_id: usuario_id,
            ultimo_erro: None::<String>,
            impresso_em: None::<Timestamp>,
        })
        .await
    })
    .await
}

pub fn hash_do_segredo(segredo: &str) -> String {
    hex::encode(Sha256::digest(segredo.as_bytes()))
}

/// Cria um agente para a loja e devolve o token, que só aparece aqui.
pub async fn criar_agente(loja: i64, nome: &str) -> laravel::Result<(AgenteImpressao, String)> {
    let segredo = str::random(48);
    let hash = hash_do_segredo(&segredo);
    let agente = em_loja(loja, async |_| {
        create!(AgenteImpressao {
            tenant_id: loja,
            nome: nome,
            segredo_hash: hash,
            ultimo_contato_em: None::<Timestamp>,
            revogado_em: None::<Timestamp>,
        })
        .await
    })
    .await?;
    let token = format!("{loja}.{}.{segredo}", agente.id);
    Ok((agente, token))
}

/// Minutos que o código de pareamento vale.
pub const VALIDADE_DO_CODIGO_MIN: i32 = 15;

/// Gera um código de pareamento de uso único para um agente com esse nome. Só o hash fica no banco;
/// o código (`{loja}-{segredo}`) aparece uma vez, para o gerente levar ao agente.
pub async fn gerar_codigo_de_pareamento(loja: i64, nome: &str, usuario_id: i64) -> laravel::Result<String> {
    let segredo = str::random(12);
    let hash = hash_do_segredo(&segredo);
    let minutos = VALIDADE_DO_CODIGO_MIN;
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "INSERT INTO codigos_de_pareamento (tenant_id, nome, codigo_hash, criado_por, expira_em, created_at, updated_at)
             VALUES ({loja}, {nome}, {hash}, {usuario_id}, now() + make_interval(mins => {minutos}), now(), now())"
        )
        .insert()
        .await?;
        Ok(())
    })
    .await?;
    Ok(format!("{loja}-{segredo}"))
}

/// Troca o código de pareamento pelo token do agente. Código desconhecido, já usado ou vencido
/// devolve `None`, sem dizer qual das três coisas; o código vale uma vez só.
pub async fn trocar_codigo_por_token(codigo: &str) -> laravel::Result<Option<String>> {
    let Some((loja, segredo)) = codigo
        .trim()
        .split_once('-')
        .and_then(|(loja, segredo)| Some((loja.parse::<i64>().ok()?, segredo)))
        .filter(|(_, segredo)| !segredo.is_empty())
    else {
        return Ok(None);
    };
    let hash = hash_do_segredo(segredo);
    let segredo_do_agente = str::random(48);
    let hash_do_agente = hash_do_segredo(&segredo_do_agente);
    let agente = em_loja(loja, async |tx| {
        let Some((codigo_id, nome)) = db::query!(
            tx,
            "UPDATE codigos_de_pareamento SET usado_em = now(), updated_at = now()
             WHERE codigo_hash = {hash} AND usado_em IS NULL AND expira_em > now()
             RETURNING id, nome"
        )
        .select_as::<(i64, String)>()
        .await?
        .into_iter()
        .next() else {
            return Ok(None);
        };
        let agente = db::query!(
            tx,
            "INSERT INTO agentes_impressao (tenant_id, nome, segredo_hash, created_at, updated_at)
             VALUES ({loja}, {nome}, {hash_do_agente}, now(), now()) RETURNING id"
        )
        .scalar::<i64>()
        .await?;
        db::query!(
            tx,
            "UPDATE codigos_de_pareamento SET agente_id = {agente} WHERE id = {codigo_id}"
        )
        .update()
        .await?;
        Ok(agente)
    })
    .await?;
    Ok(agente.map(|agente| format!("{loja}.{agente}.{segredo_do_agente}")))
}

/// Revoga o agente: o token dele deixa de entrar. Devolve se havia agente ativo com esse id.
pub async fn revogar_agente(loja: i64, agente: i64) -> laravel::Result<bool> {
    let alterados = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE agentes_impressao SET revogado_em = now(), updated_at = now()
             WHERE id = {agente} AND revogado_em IS NULL"
        )
        .update()
        .await
    })
    .await?;
    Ok(alterados > 0)
}

/// Separa o token em loja, agente e segredo. Token malformado não identifica ninguém.
pub fn ler_token(token: &str) -> Option<(i64, i64, &str)> {
    let mut partes = token.splitn(3, '.');
    let loja = partes.next()?.parse().ok()?;
    let agente = partes.next()?.parse().ok()?;
    let segredo = partes.next().filter(|segredo| !segredo.is_empty())?;
    Some((loja, agente, segredo))
}

/// Identifica o agente pelo token: devolve a loja dele. Token inválido, de agente revogado
/// ou com segredo errado responde 401 sem dizer qual das três coisas falhou.
pub async fn loja_do_agente(token: Option<&str>) -> laravel::Result<i64> {
    let nao_autorizado = || laravel::abort(401);
    let (loja, agente, segredo) = token.and_then(ler_token).ok_or_else(nao_autorizado)?;
    let hash = hash_do_segredo(segredo);
    let reconhecido = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE agentes_impressao SET ultimo_contato_em = now()
             WHERE id = {agente} AND segredo_hash = {hash} AND revogado_em IS NULL"
        )
        .update()
        .await
    })
    .await?;
    if reconhecido == 0 {
        return Err(nao_autorizado());
    }
    Ok(loja)
}

/// Documentos que a loja ainda precisa imprimir: novos e os que falharam, do mais antigo ao mais novo.
/// Comanda de estação sem impressora fica retida até a estação ganhar uma (RF-07, erro).
pub async fn fila_da_loja(loja: i64) -> laravel::Result<Vec<DocumentoParaImprimir>> {
    em_loja(loja, async |tx| {
        let pontos: std::collections::HashMap<String, String> = db::query!(
            tx,
            "SELECT p.ponto, i.conexao, i.endereco FROM pontos_de_impressao p
             JOIN impressoras i ON i.id = p.impressora_id"
        )
        .select_as::<(String, String, String)>()
        .await?
        .into_iter()
        .map(|(ponto, conexao, endereco)| (ponto, saida_da_impressora(&conexao, &endereco)))
        .collect();
        let documentos = db::query!(
            tx,
            "SELECT d.id, d.tipo, d.conteudo, i.conexao, i.endereco FROM documentos_impressao d
             LEFT JOIN estacoes e ON e.id = d.estacao_id
             LEFT JOIN impressoras i ON i.id = e.impressora_id
             WHERE d.estado IN ('pendente', 'falha')
               AND (d.estacao_id IS NULL OR e.impressora_id IS NOT NULL)
             ORDER BY d.created_at, d.id"
        )
        .select_as::<(Uuid, String, String, Option<String>, Option<String>)>()
        .await?;
        Ok(documentos
            .into_iter()
            .map(|(id, tipo, conteudo, conexao, endereco)| {
                let saida = match (conexao, endereco) {
                    (Some(conexao), Some(endereco)) => Some(saida_da_impressora(&conexao, &endereco)),
                    _ => ponto_do_documento(&tipo).and_then(|ponto| pontos.get(ponto).cloned()),
                };
                DocumentoParaImprimir {
                    id,
                    tipo,
                    conteudo,
                    saida,
                }
            })
            .collect())
    })
    .await
}

/// Documento que não imprimiu, como o operador vê no PDV (H45 CA1).
#[derive(Debug, Clone, Serialize, db::FromRow)]
pub struct DocumentoComFalha {
    pub id: Uuid,
    pub tipo: String,
    /// Primeira linha do documento, ex.: "COZINHA - Pedido A1B2-0001".
    pub titulo: String,
    pub ultimo_erro: Option<String>,
    pub tentativas: i32,
}

pub async fn falhas_da_loja(loja: i64) -> laravel::Result<Vec<DocumentoComFalha>> {
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT id, tipo, split_part(conteudo, E'\n', 1) AS titulo, ultimo_erro, tentativas
             FROM documentos_impressao WHERE estado = 'falha' ORDER BY created_at, id"
        )
        .select_as::<DocumentoComFalha>()
        .await
    })
    .await
}

/// "Tentar de novo": o documento falho volta a pendente. Devolve se havia documento falho com esse id.
pub async fn tentar_de_novo(loja: i64, documento: Uuid) -> laravel::Result<bool> {
    let alterados = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE documentos_impressao SET estado = 'pendente', updated_at = now()
             WHERE id = {documento} AND estado = 'falha'"
        )
        .update()
        .await
    })
    .await?;
    Ok(alterados > 0)
}

pub async fn esta_em_falha(loja: i64, documento: Uuid) -> laravel::Result<bool> {
    Ok(em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT EXISTS (SELECT 1 FROM documentos_impressao WHERE id = {documento} AND estado = 'falha')"
        )
        .scalar::<bool>()
        .await
    })
    .await?
    .unwrap_or(false))
}

/// Tira da fila um documento falho, ligado à auditoria que autorizou o descarte (H45 CA2).
pub async fn descartar(loja: i64, documento: Uuid, auditoria: i64) -> laravel::Result<bool> {
    let alterados = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE documentos_impressao
             SET estado = 'descartado', descarte_auditoria_id = {auditoria}, updated_at = now()
             WHERE id = {documento} AND estado = 'falha'"
        )
        .update()
        .await
    })
    .await?;
    Ok(alterados > 0)
}

/// Documento na tela Impressões (H46): o que saiu, de quem e quando.
#[derive(Debug, Clone, Serialize, db::FromRow)]
pub struct DocumentoRecente {
    pub id: Uuid,
    pub tipo: String,
    pub titulo: String,
    pub estado: String,
    pub quando: String,
    pub reimpressao: bool,
}

/// Os 50 documentos mais recentes da loja; com `so_de`, só os dessa pessoa.
pub async fn documentos_recentes(loja: i64, so_de: Option<i64>) -> laravel::Result<Vec<DocumentoRecente>> {
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT id, tipo, split_part(conteudo, E'\n', 1) AS titulo, estado,
                    to_char(created_at AT TIME ZONE 'America/Sao_Paulo', 'DD/MM HH24:MI') AS quando,
                    original_id IS NOT NULL AS reimpressao
             FROM documentos_impressao
             WHERE {so_de}::bigint IS NULL OR usuario_id = {so_de}
             ORDER BY created_at DESC, id LIMIT 50"
        )
        .select_as::<DocumentoRecente>()
        .await
    })
    .await
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecusaDeReimpressao {
    NaoEncontrado,
    DeOutraPessoa,
    AindaNaoImpresso,
}

/// Linha que marca a cópia no papel.
pub const MARCA_DE_REIMPRESSAO: &str = "*** REIMPRESSÃO ***";

/// Reimprime: documento novo, de quem pediu, ligado ao original, com a marca no fim (H46 CA1). Com
/// `so_proprios`, só documento gerado pela própria pessoa (CA3).
pub async fn reimprimir(
    loja: i64,
    original: Uuid,
    usuario_id: i64,
    so_proprios: bool,
) -> laravel::Result<Result<Uuid, RecusaDeReimpressao>> {
    em_loja(loja, async |tx| {
        let Some((tipo, conteudo, estacao, dono, estado)) = db::query!(
            tx,
            "SELECT tipo, conteudo, estacao_id, usuario_id, estado FROM documentos_impressao WHERE id = {original}"
        )
        .select_as::<(String, String, Option<i64>, Option<i64>, String)>()
        .await?
        .into_iter()
        .next() else {
            return Ok(Err(RecusaDeReimpressao::NaoEncontrado));
        };
        if so_proprios && dono != Some(usuario_id) {
            return Ok(Err(RecusaDeReimpressao::DeOutraPessoa));
        }
        if estado != "impresso" {
            return Ok(Err(RecusaDeReimpressao::AindaNaoImpresso));
        }
        let conteudo = format!("{conteudo}\n{MARCA_DE_REIMPRESSAO}");
        let novo = db::query!(
            tx,
            "INSERT INTO documentos_impressao (tenant_id, tipo, conteudo, estacao_id, usuario_id, original_id,
                                              created_at, updated_at)
             VALUES ({loja}, {tipo}, {conteudo}, {estacao}, {usuario_id}, {original}, now(), now())
             RETURNING id"
        )
        .scalar::<Uuid>()
        .await?
        .ok_or_else(|| laravel::Error::msg("reimpressão sem id"))?;
        Ok(Ok(novo))
    })
    .await
}

/// Registra o resultado que o agente informou. Documento de outra loja não aparece (404).
/// Falha depois de impresso não desfaz a impressão: só conta a tentativa.
pub async fn registrar_resultado(loja: i64, documento: Uuid, resultado: ResultadoImpressao) -> laravel::Result<()> {
    let motivo = resultado.motivo;
    let alterados = em_loja(loja, async |tx| match resultado.resultado {
        Resultado::Impresso => {
            db::query!(
                tx,
                "UPDATE documentos_impressao
                 SET estado = CASE WHEN estado = 'descartado' THEN estado ELSE 'impresso' END,
                     impresso_em = COALESCE(impresso_em, now()), updated_at = now()
                 WHERE id = {documento}"
            )
            .update()
            .await
        }
        Resultado::Falha => {
            db::query!(
                tx,
                "UPDATE documentos_impressao
                 SET estado = CASE WHEN estado IN ('impresso', 'descartado') THEN estado ELSE 'falha' END,
                     tentativas = tentativas + 1, ultimo_erro = {motivo}, updated_at = now()
                 WHERE id = {documento}"
            )
            .update()
            .await
        }
    })
    .await?;
    if alterados == 0 {
        return Err(laravel::abort(404));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cupom_fiscal_e_documentos_do_caixa_vao_para_o_caixa() {
        for tipo in [
            "cupom_fiscal",
            "pagamento",
            "fechamento",
            "sangria",
            "suprimento",
            "pix",
        ] {
            assert_eq!(ponto_do_documento(tipo), Some("caixa"), "{tipo}");
        }
        for tipo in ["ficha", "retirada", "pre_conta"] {
            assert_eq!(ponto_do_documento(tipo), Some("balcao"), "{tipo}");
        }
        assert_eq!(ponto_do_documento("comanda_cozinha"), Some("cozinha"));
        assert_eq!(ponto_do_documento("outro"), None);
        for tipo in DOCUMENTOS_ATIVAVEIS {
            assert!(matches!(ponto_do_documento(tipo), Some("caixa" | "balcao")), "{tipo}");
        }
    }
}

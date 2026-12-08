//! Sincronização dos eventos do aparelho (RF-23, arquitetura 8.4, D-07, D-09).
//!
//! Cada evento é gravado uma vez por loja e UUID. O reenvio devolve o resultado guardado, sem
//! novo efeito. Evento que o servidor não sabe aplicar fica `rejeitado` com motivo; recusado por
//! permissão fica em `conflito`: nada some.

use laravel::db::{self, AnyTransaction};
use laravel::http::Request;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::validation::ValidatesRequest;
use serde::Serialize;

use crate::acesso::PerfilNaLoja;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[laravel::input]
pub struct EventoDoAparelho {
    pub id: Uuid,
    pub loja: i64,
    #[validate(required, max_length(60))]
    pub tipo: String,
    #[validate(required, max_length(80))]
    pub aparelho: String,
    #[validate(required, min_value(1))]
    pub sequencia: i64,
    pub criado_em: Timestamp,
    pub dados: serde_json::Value,
}

#[laravel::input]
pub struct LoteDeEventos {
    #[validate(required, max_items(100))]
    pub eventos: Vec<EventoDoAparelho>,
}

// Eventos do aparelho são vendas: só quem cria venda sincroniza (matriz de permissões).
impl ValidatesRequest for LoteDeEventos {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        crate::acesso::autorizar(request, Permissao::VendasCriar).await
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq, db::FromRow)]
pub struct ResultadoDoEvento {
    pub id: Uuid,
    pub estado: String,
    pub motivo: Option<String>,
}

/// Aplica o efeito do evento na mesma transação. Os outros tipos entram nas fases seguintes
/// (`impressao_solicitada`). `Ok(Err(motivo))` rejeita.
async fn aplicar(
    tx: &mut AnyTransaction<'_>,
    evento: &EventoDoAparelho,
    usuario_id: i64,
    perfil: Option<&PerfilNaLoja>,
) -> laravel::Result<Result<(), String>> {
    let qualquer_caixa = perfil.is_some_and(PerfilNaLoja::opera_qualquer_caixa);
    match evento.tipo.as_str() {
        "venda_criada" => crate::vendas::criar(tx, evento, usuario_id).await,
        "movimento_caixa" => crate::caixa::movimentar(tx, evento, usuario_id, qualquer_caixa).await,
        "pagamento_registrado" => crate::pagamentos::registrar(tx, evento, usuario_id, qualquer_caixa).await,
        "pix_confirmado" => crate::pagamentos::confirmar_pix(tx, evento, usuario_id, qualquer_caixa).await,
        tipo => Ok(Err(format!("Tipo de evento desconhecido: {tipo}"))),
    }
}

/// Recusa por permissão: o evento fica em `conflito`, visível para Gerente e Proprietário resolverem,
/// e não some como rejeitado (H61, arquitetura 8.6). O lote já exige quem vende; movimento e
/// recebimento exigem também quem opera caixa (o perfil é editável e pode mudar durante a queda).
fn sem_permissao(evento: &EventoDoAparelho, perfil: Option<&PerfilNaLoja>) -> Option<String> {
    let pode = |permissao| perfil.is_some_and(|perfil| perfil.permissoes().contains(&permissao));
    match evento.tipo.as_str() {
        "movimento_caixa" | "pagamento_registrado" | "pix_confirmado" if !pode(Permissao::CaixaOperar) => {
            Some("Sem permissão para operar caixa.".to_string())
        }
        _ => None,
    }
}

/// Processa o lote em ordem de aparelho e sequência. Todos os eventos devem ser da loja ativa.
pub async fn receber(
    loja: i64,
    usuario_id: i64,
    mut eventos: Vec<EventoDoAparelho>,
) -> laravel::Result<Vec<ResultadoDoEvento>> {
    if eventos.iter().any(|evento| evento.loja != loja) {
        return Err(laravel::abort(403));
    }
    eventos.sort_by(|a, b| (&a.aparelho, a.sequencia).cmp(&(&b.aparelho, b.sequencia)));
    let perfil = crate::acesso::perfil_na_loja(loja, usuario_id).await?;

    let mut resultados = Vec::with_capacity(eventos.len());
    for evento in &eventos {
        resultados.push(receber_um(loja, usuario_id, perfil.as_ref(), evento).await?);
    }
    Ok(resultados)
}

async fn receber_um(
    loja: i64,
    usuario_id: i64,
    perfil: Option<&PerfilNaLoja>,
    evento: &EventoDoAparelho,
) -> laravel::Result<ResultadoDoEvento> {
    em_loja(loja, async |tx| {
        let id = evento.id;
        let anterior = db::query!(
            tx,
            "SELECT id, estado, motivo FROM eventos_sincronizacao WHERE id = {id}"
        )
        .select_as::<ResultadoDoEvento>()
        .await?;
        if let Some(anterior) = anterior.into_iter().next() {
            return Ok(anterior);
        }

        // Efeito e registro na mesma transação: se o registro falhar, o efeito é desfeito.
        let (estado, motivo) = match sem_permissao(evento, perfil) {
            Some(motivo) => ("conflito", Some(motivo)),
            None => match aplicar(tx, evento, usuario_id, perfil).await? {
                Ok(()) => ("confirmado", None),
                Err(motivo) => ("rejeitado", Some(motivo)),
            },
        };
        let (aparelho, sequencia, tipo, criado_em) =
            (&evento.aparelho, evento.sequencia, &evento.tipo, evento.criado_em);
        let dados = evento.dados.to_string();
        let gravado = db::query!(
            tx,
            "INSERT INTO eventos_sincronizacao
                 (id, tenant_id, usuario_id, aparelho, sequencia, tipo, dados, criado_no_aparelho_em,
                  estado, motivo, created_at, updated_at)
             VALUES ({id}, {loja}, {usuario_id}, {aparelho}, {sequencia}, {tipo}, {dados}::jsonb, {criado_em},
                     {estado}, {motivo}, now(), now())
             ON CONFLICT (tenant_id, id) DO NOTHING
             RETURNING id, estado, motivo"
        )
        .select_as::<ResultadoDoEvento>()
        .await?;

        match gravado.into_iter().next() {
            Some(resultado) => Ok(resultado),
            // Outro envio do mesmo evento gravou primeiro: vale o resultado dele.
            None => db::query!(
                tx,
                "SELECT id, estado, motivo FROM eventos_sincronizacao WHERE id = {id}"
            )
            .select_as::<ResultadoDoEvento>()
            .await?
            .into_iter()
            .next()
            .ok_or_else(|| laravel::Error::msg("evento sumiu depois do conflito")),
        }
    })
    .await
}

//! Autorização sensível na hora (H24, RF-19 CA4, RN-03, RNF-04).
//!
//! Quem pede (um vendedor, por exemplo) informa o e-mail e a senha de um Gerente ou Proprietário
//! ativo da mesma loja no momento da ação. Aceita, a auditoria grava ação, quem pediu, quem autorizou,
//! motivo e data/hora. Recusada, nada é gravado.

use laravel::db;
use laravel::rate_limit::{self, Limit};
use serde::Serialize;

use crate::acesso::perfil_na_loja;
use crate::convites::usuario_pelo_email;
use crate::tenant::em_loja;

/// As ações da RN-03.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AcaoSensivel {
    DescontoAcimaDoLimite,
    Cancelamento,
    Estorno,
    Reabertura,
    /// Tirar da fila um documento que não imprimiu (H45, RN-09).
    DescarteDeImpressao,
}

impl AcaoSensivel {
    pub fn nome(self) -> &'static str {
        match self {
            AcaoSensivel::DescontoAcimaDoLimite => "desconto_acima_do_limite",
            AcaoSensivel::Cancelamento => "cancelamento",
            AcaoSensivel::Estorno => "estorno",
            AcaoSensivel::Reabertura => "reabertura",
            AcaoSensivel::DescarteDeImpressao => "descarte_de_impressao",
        }
    }
}

pub struct Pedido<'a> {
    pub loja: i64,
    pub solicitante_id: i64,
    pub acao: AcaoSensivel,
    pub email: &'a str,
    pub senha: &'a str,
    pub motivo: &'a str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recusa {
    /// E-mail sem conta, senha errada ou pessoa sem vínculo ativo nesta loja: a mesma resposta para
    /// não revelar quem é gerente de qual loja.
    CredenciaisInvalidas,
    /// A pessoa existe na loja, mas não é Gerente nem Proprietário.
    SemPerfilParaAutorizar,
    MuitasTentativas,
}

impl Recusa {
    pub fn mensagem(self) -> &'static str {
        match self {
            Recusa::CredenciaisInvalidas => "E-mail ou senha de quem autoriza não conferem.",
            Recusa::SemPerfilParaAutorizar => "Só Gerente ou Proprietário desta loja pode autorizar.",
            Recusa::MuitasTentativas => "Muitas tentativas. Espere um minuto e tente de novo.",
        }
    }
}

/// Gerente ou Proprietário ativo da loja que autoriza na hora: confere e-mail e senha, com limite de
/// tentativas. Não grava nada; quem chama grava a auditoria junto com a ação.
pub async fn quem_autoriza(loja: i64, email: &str, senha: &str) -> laravel::Result<Result<i64, Recusa>> {
    // Até 5 tentativas por minuto para o mesmo autorizador na mesma loja.
    let limite = Limit::per_minute(5);
    let chave = format!("autorizacao:{}|{}", loja, email.to_lowercase());
    if rate_limit::check(&chave, limite).await?.is_err() {
        return Ok(Err(Recusa::MuitasTentativas));
    }

    let autorizador = match usuario_pelo_email(&email.to_lowercase()).await? {
        Some(usuario) if laravel::hash::check(senha, &usuario.password).await => usuario,
        _ => {
            rate_limit::hit(&chave, limite).await?;
            return Ok(Err(Recusa::CredenciaisInvalidas));
        }
    };
    let autorizador_id = autorizador.id as i64;
    let Some(perfil) = perfil_na_loja(loja, autorizador_id).await? else {
        rate_limit::hit(&chave, limite).await?;
        return Ok(Err(Recusa::CredenciaisInvalidas));
    };
    if !perfil.opera_qualquer_caixa() {
        return Ok(Err(Recusa::SemPerfilParaAutorizar));
    }
    rate_limit::clear(&chave).await?;
    Ok(Ok(autorizador_id))
}

/// Confere quem autoriza e grava a auditoria. Devolve o id da auditoria quando aceita.
pub async fn sensivel(pedido: Pedido<'_>) -> laravel::Result<Result<i64, Recusa>> {
    let autorizador_id = match quem_autoriza(pedido.loja, pedido.email, pedido.senha).await? {
        Ok(autorizador_id) => autorizador_id,
        Err(recusa) => return Ok(Err(recusa)),
    };
    let (loja, solicitante, acao, motivo) = (pedido.loja, pedido.solicitante_id, pedido.acao.nome(), pedido.motivo);
    let id = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "INSERT INTO auditorias (tenant_id, acao, usuario_id, autorizador_id, motivo, created_at, updated_at)
             VALUES ({loja}, {acao}, {solicitante}, {autorizador_id}, {motivo}, now(), now())
             RETURNING id"
        )
        .scalar::<i64>()
        .await
    })
    .await?
    .ok_or_else(|| laravel::Error::msg("auditoria sem id"))?;
    Ok(Ok(id))
}

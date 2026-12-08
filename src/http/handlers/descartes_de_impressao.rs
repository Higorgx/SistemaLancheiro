//! Descarte de documento que não imprimiu (H45 CA2, RN-09): só com Gerente ou Proprietário
//! autorizando na hora e com motivo; a auditoria guarda quem pediu, quem autorizou e por quê.

use laravel::auth::Authenticated;
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::{ValidatesRequest, invalid};

use crate::acesso::{autorizar, loja_ativa};
use crate::autorizacao::{self, AcaoSensivel, Pedido, Recusa};
use crate::impressao;
use crate::models::User;
use crate::permissoes::Permissao;

#[laravel::input]
pub struct Descarte {
    #[validate(required.message("Informe o e-mail de quem autoriza."))]
    email: String,
    #[validate(required.message("Informe a senha de quem autoriza."))]
    senha: String,
    #[validate(
        required.message("Diga por que o documento vai ser descartado."),
        max_length(200).message("Use no máximo 200 caracteres.")
    )]
    motivo: String,
}

impl ValidatesRequest for Descarte {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::VendasCriar).await
    }
}

pub async fn store(
    usuario: Authenticated<User>,
    Params(documento): Params<Uuid>,
    Valid(dados): Valid<Descarte>,
) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    if !impressao::esta_em_falha(loja, documento).await? {
        return Err(laravel::abort(404));
    }
    let motivo = format!("Documento {documento}: {}", dados.motivo.trim());
    let auditoria = match autorizacao::sensivel(Pedido {
        loja,
        solicitante_id: usuario.id as i64,
        acao: AcaoSensivel::DescarteDeImpressao,
        email: &dados.email,
        senha: &dados.senha,
        motivo: &motivo,
    })
    .await?
    {
        Ok(auditoria) => auditoria,
        Err(recusa @ (Recusa::CredenciaisInvalidas | Recusa::SemPerfilParaAutorizar | Recusa::MuitasTentativas)) => {
            invalid!(email => recusa.mensagem())
        }
    };
    if !impressao::descartar(loja, documento, auditoria).await? {
        return Err(laravel::abort(404));
    }
    inertia::flash(
        "aviso",
        "Documento descartado. O descarte ficou registrado na auditoria.",
    )?;
    Ok(Redirect::back())
}

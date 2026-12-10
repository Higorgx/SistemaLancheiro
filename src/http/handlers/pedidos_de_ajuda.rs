//! Sem acesso ao e-mail nem ao aplicativo do segundo fator: o pedido vai por e-mail à equipe da
//! plataforma, que responde em 3 a 5 dias úteis no contato informado.

use laravel::db;
use laravel::inertia;
use laravel::mail;
use laravel::prelude::*;

use crate::tenant::na_plataforma;

#[laravel::input]
#[validate(anyone)]
pub struct PedidoDeAjuda {
    #[validate(required.message("Informe seu nome."), max_length(120))]
    nome: String,
    #[validate(required.message("Informe um contato: e-mail ou telefone."), max_length(120))]
    contato: String,
    #[validate(required.message("Conte o que aconteceu."), max_length(2000).message("Use no máximo 2000 caracteres."))]
    mensagem: String,
}

#[derive(laravel::mail::Mailable)]
#[mail(subject = "Pedido de ajuda para entrar: {nome}")]
pub struct AjudaParaEntrar {
    pub nome: String,
    pub contato: String,
    pub mensagem: String,
}

pub async fn store(Valid(pedido): Valid<PedidoDeAjuda>) -> laravel::Result<Redirect> {
    // ponytail: o pedido só existe no e-mail da equipe; uma fila na plataforma, se o volume pedir.
    let equipe = na_plataforma(async |tx| {
        db::query!(
            tx,
            "SELECT u.email FROM administradores_da_plataforma a JOIN users u ON u.id = a.usuario_id
             WHERE a.ativo"
        )
        .select_as::<(String,)>()
        .await
    })
    .await?;
    for (email,) in equipe {
        mail::to(&email)
            .queue(AjudaParaEntrar {
                nome: pedido.nome.trim().to_string(),
                contato: pedido.contato.trim().to_string(),
                mensagem: pedido.mensagem.trim().to_string(),
            })
            .await?;
    }
    inertia::flash(
        "aviso",
        "Pedido enviado ao suporte. A resposta chega no contato informado em 3 a 5 dias úteis.",
    )?;
    Ok(Redirect::back())
}

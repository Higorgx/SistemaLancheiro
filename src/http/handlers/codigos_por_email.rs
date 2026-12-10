//! Perdeu o aplicativo do segundo fator, mas tem o e-mail: um código de 6 números chega por e-mail e
//! vale no lugar do código do aplicativo (pedido do usuário, 2026-12-10).

use laravel::inertia;
use laravel::mail;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::invalid;

use crate::http::handlers::codigos_de_login::{self, VALIDADE_EM_SEGUNDOS};
use crate::http::handlers::sessions::{self, SESSAO_LOGIN_PENDENTE};
use crate::models::User;
use crate::segundo_fator;
use crate::tenant::na_plataforma;

/// Código mandado por e-mail: (id da pessoa, código, até quando vale).
pub const SESSAO_CODIGO_POR_EMAIL: &str = "codigo_por_email";

#[derive(laravel::mail::Mailable)]
#[mail(subject = "Seu código para entrar no Lancheiro")]
pub struct CodigoParaEntrar {
    pub nome: String,
    pub codigo: String,
}

/// Um código por minuto para a mesma pessoa. A equipe da plataforma fica de fora: lá o segundo fator
/// é obrigatório (D-105) e o e-mail sozinho não basta.
pub async fn store(session: Session) -> laravel::Result<Redirect> {
    let Some(usuario_id) = codigos_de_login::pendente(&session) else {
        return Ok(redirect!(sessions::create));
    };
    if crate::plataforma::eh_administrador(usuario_id).await? {
        invalid!(codigo => "Quem é da equipe da plataforma entra só com o aplicativo. Peça a outro administrador para desligar o segundo fator.");
    }
    let limite = Limit::per_minute(1);
    let chave = format!("codigo-por-email:{usuario_id}");
    if rate_limit::check(&chave, limite).await?.is_err() {
        invalid!(codigo => "Já mandamos um código há pouco. Espere um minuto para pedir outro.");
    }
    rate_limit::hit(&chave, limite).await?;

    let usuario = na_plataforma(async |_| User::find(usuario_id).await)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let codigo = segundo_fator::codigo(&segundo_fator::gerar_segredo(), 0)
        .ok_or_else(|| laravel::Error::msg("código sem valor"))?;
    let agora = laravel::time::Timestamp::now().as_second();
    // ponytail: o código fica na sessão do servidor, junto com o login pendente; quem lê a sessão já
    // poderia tomá-la. Guardar só o hash se a sessão sair do servidor.
    session.put(
        SESSAO_CODIGO_POR_EMAIL,
        (usuario_id, codigo.clone(), agora + VALIDADE_EM_SEGUNDOS),
    );
    // O código vale o mesmo tempo que o login pendente, que recomeça agora.
    session.put(SESSAO_LOGIN_PENDENTE, (usuario_id, agora));
    mail::to(&usuario.email)
        .queue(CodigoParaEntrar {
            nome: usuario.name.clone(),
            codigo,
        })
        .await?;
    inertia::flash("aviso", "Mandamos um código para o seu e-mail. Ele vale por 5 minutos.")?;
    Ok(redirect!(codigos_de_login::create))
}

/// O código digitado é o que foi por e-mail para esta pessoa e ainda vale.
pub fn confere(session: &Session, usuario_id: u64, digitado: &str) -> bool {
    let Some((dono, codigo, ate)): Option<(u64, String, i64)> = session.get(SESSAO_CODIGO_POR_EMAIL) else {
        return false;
    };
    dono == usuario_id && laravel::time::Timestamp::now().as_second() <= ate && codigo == digitado.trim()
}

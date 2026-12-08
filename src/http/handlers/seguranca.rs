//! Ativação do segundo fator pelo Proprietário (H25 CA1, CA3).

use laravel::auth::Authenticated;
use laravel::http::Request;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};

use crate::acesso::{autorizar, exigir};
use crate::models::User;
use crate::permissoes::Permissao;
use crate::segundo_fator;

/// Segredo gerado e ainda não confirmado por um código.
const SESSAO_SEGREDO_PENDENTE: &str = "totp_pendente";

// O fator é oferecido ao Proprietário (o único com a gestão de usuários); os outros perfis não
// precisam dele.
const PERMISSAO: Permissao = Permissao::UsuariosGerenciar;

#[laravel::input]
pub struct Confirmacao {
    #[validate(required.message("Informe o código do aplicativo."))]
    codigo: String,
}

impl ValidatesRequest for Confirmacao {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, PERMISSAO).await
    }
}

pub async fn edit(usuario: Authenticated<User>, session: Session) -> laravel::Result<Page> {
    exigir(usuario.id, PERMISSAO).await?;
    if segundo_fator::do_usuario(usuario.id).await?.is_some() {
        return Ok(inertia::render("Seguranca/Edit", props! { ativo => true }));
    }
    let segredo = match session.get::<String>(SESSAO_SEGREDO_PENDENTE) {
        Some(segredo) => segredo,
        None => {
            let novo = segundo_fator::gerar_segredo();
            session.put(SESSAO_SEGREDO_PENDENTE, novo.clone());
            novo
        }
    };
    let uri = segundo_fator::uri(&usuario.email, &segredo);
    Ok(inertia::render(
        "Seguranca/Edit",
        props! { ativo => false, segredo, uri },
    ))
}

pub async fn store(
    usuario: Authenticated<User>,
    session: Session,
    Valid(dados): Valid<Confirmacao>,
) -> laravel::Result<Redirect> {
    let Some(segredo) = session.get::<String>(SESSAO_SEGREDO_PENDENTE) else {
        return Ok(redirect!(edit));
    };
    let Some(passo) = segundo_fator::conferir(&segredo, &dados.codigo, None) else {
        invalid!(codigo => "Código errado ou vencido. Confira o aplicativo e tente de novo.");
    };
    segundo_fator::ativar(usuario.id, &segredo, passo).await?;
    session.forget(SESSAO_SEGREDO_PENDENTE);

    inertia::flash("aviso", "Segundo fator ativado. O próximo login vai pedir o código.")?;
    Ok(redirect!(edit))
}

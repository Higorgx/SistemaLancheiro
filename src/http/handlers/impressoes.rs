//! Tela Impressões (H46): os documentos recentes, com reimpressão e "Tentar de novo".

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};

use crate::acesso::{exigir, loja_ativa};
use crate::http::handlers::reimpressoes::so_proprios;
use crate::impressao;
use crate::models::User;
use crate::permissoes::Permissao;

pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::Reimprimir).await?;
    let loja = loja_ativa()?;
    let usuario_id = usuario.id as i64;
    let so_de = so_proprios(loja, usuario_id).await?.then_some(usuario_id);
    let documentos = impressao::documentos_recentes(loja, so_de).await?;
    Ok(inertia::render(
        "Impressoes/Index",
        props! { documentos, so_proprios => so_de.is_some() },
    ))
}

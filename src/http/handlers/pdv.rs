use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};

use crate::acesso::{exigir, loja_ativa};
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

/// O PDV recebe os aparelhos com caixa aberto: só recebe quem está num deles (H38, RF-09).
pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::VendasCriar).await?;
    let loja = loja_ativa()?;
    let caixas_abertos = em_loja(loja, async |tx| {
        let linhas = db::query!(tx, "SELECT aparelho FROM caixas WHERE fechado_em IS NULL")
            .select()
            .await?;
        linhas
            .iter()
            .map(|linha| linha.try_get::<String>("aparelho"))
            .collect::<laravel::Result<Vec<_>>>()
    })
    .await?;
    Ok(inertia::render("PDV/Index", props! { caixas_abertos }))
}

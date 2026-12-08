use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};

use crate::acesso::{exigir, loja_ativa, perfil_na_loja};
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

/// O PDV recebe os aparelhos com caixa aberto: só recebe quem está num deles (H38, RF-09).
pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::VendasCriar).await?;
    let loja = loja_ativa()?;
    let usuario_id = usuario.id as i64;
    // Vendedor só recebe no caixa que abriu (H40).
    let qualquer_caixa = perfil_na_loja(loja, usuario_id)
        .await?
        .is_some_and(|perfil| perfil.opera_qualquer_caixa());
    let caixas_abertos = em_loja(loja, async |tx| {
        let linhas = db::query!(
            tx,
            "SELECT aparelho FROM caixas
             WHERE fechado_em IS NULL AND ({qualquer_caixa} OR usuario_id = {usuario_id})"
        )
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

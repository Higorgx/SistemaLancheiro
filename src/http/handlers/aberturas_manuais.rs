//! Abrir e fechar a loja pelo botão (H180 CA2), só no modo manual. Quem pausa pedidos também
//! abre e fecha.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::acesso::{exigir, loja_ativa};
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

async fn abrir_ou_fechar(usuario: &User, aberta: bool) -> laravel::Result<()> {
    exigir(usuario.id, Permissao::ProdutosEditar).await?;
    let loja = loja_ativa()?;
    let alteradas = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE configuracoes_loja SET aberta_agora = {aberta}, updated_at = now() WHERE abertura = 'manual'"
        )
        .update()
        .await
    })
    .await?;
    if alteradas == 0 {
        invalid!(abertura => "A loja abre e fecha pelos horários. Para usar o botão, escolha abertura manual em Configurações.");
    }
    Ok(())
}

pub async fn store(usuario: Authenticated<User>) -> laravel::Result<Redirect> {
    abrir_ou_fechar(&usuario, true).await?;
    inertia::flash("aviso", "Loja aberta.")?;
    Ok(Redirect::back())
}

pub async fn destroy(usuario: Authenticated<User>) -> laravel::Result<Redirect> {
    abrir_ou_fechar(&usuario, false).await?;
    inertia::flash("aviso", "Loja fechada.")?;
    Ok(Redirect::back())
}

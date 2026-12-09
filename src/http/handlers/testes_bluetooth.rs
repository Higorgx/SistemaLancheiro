//! Página de teste da impressora Bluetooth do aparelho (Web Serial e Web Bluetooth, sem app): só
//! confere se o navegador conecta e imprime; nada é gravado.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page};
use laravel::prelude::*;

use crate::acesso::exigir;
use crate::models::User;
use crate::permissoes::Permissao;

pub async fn show(usuario: Authenticated<User>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::Impressoras).await?;
    Ok(inertia::render("Impressoras/TesteBluetooth", serde_json::json!({})))
}

use laravel::auth::Authenticated;
use laravel::broadcast::Channels;
use laravel::prelude::*;

use crate::acesso::lojas_do_usuario;
use crate::models::User;

pub fn routes(channel: &mut Channels) {
    channel.private("loja.{loja}.cozinha", da_loja);
    channel.private("loja.{loja}.mesas", da_loja);
}

/// Só quem tem vínculo ativo com a loja ouve a cozinha e as mesas dela.
async fn da_loja(Params(loja): Params<i64>, usuario: Authenticated<User>) -> laravel::Result<bool> {
    Ok(lojas_do_usuario(usuario.id)
        .await?
        .iter()
        .any(|vinculada| vinculada.id == loja))
}

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::Params;

use crate::models::User;
use crate::plataforma;
use crate::plataforma::funcionalidades::{FUNCIONALIDADES, LIMITES};

/// Lojas de toda a plataforma com a saúde tirada do retrato de uso (H150, H151).
pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    plataforma::exigir_administrador(usuario.id).await?;
    let lojas = plataforma::lojas(None).await?;
    Ok(inertia::render("Plataforma/Lojas", props! { lojas }))
}

/// Ficha da loja (H151 CA3).
pub async fn show(usuario: Authenticated<User>, Params(loja): Params<i64>) -> laravel::Result<Page> {
    plataforma::exigir_administrador(usuario.id).await?;
    let ficha = plataforma::ficha(loja).await?;
    let catalogo = serde_json::json!({
        "funcionalidades": FUNCIONALIDADES.map(|(chave, nome)| serde_json::json!({ "chave": chave, "nome": nome })),
        "limites": LIMITES.map(|(chave, nome)| serde_json::json!({ "chave": chave, "nome": nome })),
    });
    let planos: Vec<_> = plataforma::planos::todos()
        .await?
        .into_iter()
        .map(|plano| serde_json::json!({ "id": plano.id, "nome": plano.nome, "preco_centavos": plano.preco_centavos, "ativo": plano.ativo }))
        .collect();
    Ok(inertia::render("Plataforma/Loja", props! { ficha, catalogo, planos }))
}

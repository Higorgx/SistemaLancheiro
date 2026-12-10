use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::Params;

use crate::models::User;
use crate::plataforma::funcionalidades::{FUNCIONALIDADES, LIMITES};
use crate::plataforma::{self, Papel};

/// Lojas de toda a plataforma com a saúde tirada do retrato de uso (H150, H151).
pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    plataforma::exigir_administrador(usuario.id).await?;
    let lojas = plataforma::lojas(None).await?;
    Ok(inertia::render("Plataforma/Lojas", props! { lojas }))
}

/// Ficha da loja (H151 CA3).
pub async fn show(usuario: Authenticated<User>, Params(loja): Params<i64>) -> laravel::Result<Page> {
    plataforma::exigir_administrador(usuario.id).await?;
    // O suporte não vê valores da assinatura (pesquisa, seção 4), como na visão geral.
    let com_valores = plataforma::papel(usuario.id).await? != Some(Papel::Suporte);
    let mut ficha = serde_json::to_value(plataforma::ficha(loja).await?)?;
    if !com_valores && let Some(assinatura) = ficha.get_mut("assinatura").filter(|a| a.is_object()) {
        assinatura["preco_centavos"] = serde_json::Value::Null;
        assinatura["cobrancas_abertas"] = serde_json::json!([]);
    }
    let catalogo = serde_json::json!({
        "funcionalidades": FUNCIONALIDADES.map(|(chave, nome)| serde_json::json!({ "chave": chave, "nome": nome })),
        "limites": LIMITES.map(|(chave, nome)| serde_json::json!({ "chave": chave, "nome": nome })),
    });
    let planos: Vec<_> = plataforma::planos::todos()
        .await?
        .into_iter()
        .map(|plano| {
            let preco = com_valores.then_some(plano.preco_centavos);
            serde_json::json!({ "id": plano.id, "nome": plano.nome, "preco_centavos": preco, "ativo": plano.ativo })
        })
        .collect();
    Ok(inertia::render("Plataforma/Loja", props! { ficha, catalogo, planos }))
}

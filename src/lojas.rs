//! Cadastro por autoatendimento (RF-01, UC-01, H16): primeiro a conta, depois a loja.

use laravel::db;
use laravel::hash::Password;
use laravel::model::create;

use crate::models::{Loja, Modelo, PERFIS_PADRAO, User};
use crate::tenant::na_plataforma;

/// Só a conta, sem loja: os dados da loja vêm no primeiro acesso, em `/lojas/nova` (pedido do
/// usuário, 2026-12-10). `None` quando o e-mail já tem conta.
pub async fn criar_conta(nome: &str, email: &str, senha: &Password) -> laravel::Result<Option<User>> {
    let resultado = na_plataforma(async |_| {
        create!(User {
            name: nome,
            email: email,
            password: senha,
        })
        .await
    })
    .await;
    match resultado {
        Err(erro) if db::is_unique_violation(&erro) && erro.to_string().contains("users_email") => Ok(None),
        outro => outro.map(Some),
    }
}

/// Loja nova para quem já tem conta (C-007, D-28): a pessoa da sessão vira proprietária dela.
pub async fn criar_para(usuario: &User, nome_loja: &str, modelo: Modelo) -> laravel::Result<Loja> {
    na_plataforma(async |tx| montar_loja(tx, usuario.id as i64, nome_loja, modelo).await).await
}

/// Loja, os quatro perfis padrão, o vínculo de proprietário e a configuração do modelo, dentro da
/// transação de quem chama.
async fn montar_loja(
    tx: &mut db::AnyTransaction<'_>,
    usuario_id: i64,
    nome_loja: &str,
    modelo: Modelo,
) -> laravel::Result<Loja> {
    let loja = create!(Loja { nome: nome_loja }).await?;
    let loja_id = loja.id;
    // Libera o INSERT da plataforma só nesta loja e só nesta transação (política plataforma_cria).
    let marca = loja_id.to_string();
    db::query!(tx, "SELECT set_config('app.loja_em_criacao', {marca}, true)")
        .scalar::<String>()
        .await?;

    let mut proprietario = None;
    for (chave, nome) in PERFIS_PADRAO {
        let perfil_id = db::query!(tx, "SELECT nextval('perfis_id_seq')")
            .scalar::<i64>()
            .await?
            .ok_or_else(|| laravel::Error::msg("sequência de perfis sem valor"))?;
        db::query!(
            tx,
            "INSERT INTO perfis (id, tenant_id, nome, chave, created_at, updated_at)
             VALUES ({perfil_id}, {loja_id}, {nome}, {chave}, now(), now())"
        )
        .insert()
        .await?;
        if chave == "proprietario" {
            proprietario = Some(perfil_id);
        }
    }
    let perfil_id = proprietario.ok_or_else(|| laravel::Error::msg("perfil de proprietário ausente"))?;

    db::query!(
        tx,
        "INSERT INTO vinculos_loja_usuario (tenant_id, usuario_id, perfil_id, created_at, updated_at)
         VALUES ({loja_id}, {usuario_id}, {perfil_id}, now(), now())"
    )
    .insert()
    .await?;

    let modulos = serde_json::to_string(&modelo.modulos())?;
    let modelo = serde_json::to_value(modelo)?;
    let modelo = modelo.as_str().unwrap_or_default();
    db::query!(
        tx,
        "INSERT INTO configuracoes_loja (tenant_id, modelo, modulos, created_at, updated_at)
         VALUES ({loja_id}, {modelo}, CAST({modulos} AS jsonb), now(), now())"
    )
    .insert()
    .await?;
    crate::plataforma::assinaturas::iniciar_teste(tx, loja_id).await?;

    Ok(loja)
}

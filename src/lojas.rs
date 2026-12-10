//! Cadastro de loja por autoatendimento (RF-01, UC-01, H16).

use laravel::db;
use laravel::hash::Password;
use laravel::model::create;

use crate::models::{Loja, Modelo, PERFIS_PADRAO, User};
use crate::tenant::na_plataforma;

pub struct NovaLoja<'a> {
    pub nome_pessoa: &'a str,
    pub email: &'a str,
    pub senha: &'a Password,
    pub nome_loja: &'a str,
    pub modelo: Modelo,
}

pub enum Cadastro {
    Criada { usuario: User, loja: Loja },
    EmailJaCadastrado,
}

/// Cria usuário, loja, os quatro perfis padrão, o vínculo de proprietário e a configuração do
/// modelo numa transação só: qualquer erro desfaz tudo (RF-01 CA1 a CA3). Roda com o papel de
/// plataforma, que insere em perfis e configurações sem poder lê-los (D-26).
pub async fn criar(nova: NovaLoja<'_>) -> laravel::Result<Cadastro> {
    let resultado = na_plataforma(async |tx| {
        let usuario = create!(User {
            name: nova.nome_pessoa,
            email: nova.email,
            password: nova.senha,
        })
        .await?;
        let loja = montar_loja(tx, usuario.id as i64, nova.nome_loja, nova.modelo).await?;
        Ok(Cadastro::Criada { usuario, loja })
    })
    .await;

    match resultado {
        // Só a unicidade do e-mail vira "já tem conta"; outra colisão segue como erro.
        Err(erro) if db::is_unique_violation(&erro) && erro.to_string().contains("users_email") => {
            Ok(Cadastro::EmailJaCadastrado)
        }
        outro => outro,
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

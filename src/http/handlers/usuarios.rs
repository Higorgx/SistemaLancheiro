//! Pessoas da loja e convites pendentes (RF-19). Proprietário vê tudo; Gerente, para convidar vendedor.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use serde::Serialize;

use crate::acesso::{exigir, loja_ativa, perfil_na_loja};
use crate::convites::PerfilConvidavel;
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::{em_loja, na_plataforma};

#[derive(Debug, Serialize, db::FromRow)]
struct Vinculo {
    usuario_id: i64,
    perfil: String,
    ativo: bool,
}

#[derive(Debug, Serialize, db::FromRow)]
struct ConvitePendente {
    id: i64,
    email: String,
    perfil: String,
    expira_em: laravel::time::Timestamp,
}

#[derive(Debug, Serialize)]
struct Pessoa {
    nome: String,
    email: String,
    perfil: String,
    ativo: bool,
}

/// Perfis que esta pessoa pode dar num convite: Gerente só dá Vendedor (H20 CA4).
pub fn pode_convidar_para(permissoes: &[Permissao], perfil: &PerfilConvidavel) -> bool {
    if perfil.chave.as_deref() == Some("vendedor") {
        permissoes.contains(&Permissao::VendedoresGerenciar)
    } else {
        permissoes.contains(&Permissao::UsuariosGerenciar)
    }
}

pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::VendedoresGerenciar).await?;
    let loja = loja_ativa()?;
    let permissoes = perfil_na_loja(loja, usuario.id as i64)
        .await?
        .map(|perfil| perfil.permissoes())
        .unwrap_or_default();

    let (vinculos, convites, perfis) = em_loja(loja, async |tx| {
        let vinculos = db::query!(
            tx,
            "SELECT v.usuario_id, p.nome AS perfil, v.ativo
             FROM vinculos_loja_usuario v JOIN perfis p ON p.id = v.perfil_id ORDER BY v.id"
        )
        .select_as::<Vinculo>()
        .await?;
        let convites = db::query!(
            tx,
            "SELECT c.id, c.email, p.nome AS perfil, c.expira_em
             FROM convites c JOIN perfis p ON p.id = c.perfil_id
             WHERE c.aceito_em IS NULL AND c.expira_em > now() ORDER BY c.id DESC"
        )
        .select_as::<ConvitePendente>()
        .await?;
        let perfis = db::query!(tx, "SELECT id, nome, chave FROM perfis ORDER BY id")
            .select_as::<PerfilConvidavel>()
            .await?;
        Ok((vinculos, convites, perfis))
    })
    .await?;

    // Nome e e-mail ficam em `users`, tabela da plataforma.
    let ids: Vec<i64> = vinculos.iter().map(|vinculo| vinculo.usuario_id).collect();
    let usuarios = na_plataforma(async move |_| User::query().filter(User::id.is_in(ids)).get().await).await?;
    let pessoas: Vec<Pessoa> = vinculos
        .into_iter()
        .filter_map(|vinculo| {
            let usuario = usuarios
                .iter()
                .find(|usuario| usuario.id as i64 == vinculo.usuario_id)?;
            Some(Pessoa {
                nome: usuario.name.clone(),
                email: usuario.email.clone(),
                perfil: vinculo.perfil,
                ativo: vinculo.ativo,
            })
        })
        .collect();
    let perfis: Vec<PerfilConvidavel> = perfis
        .into_iter()
        .filter(|perfil| pode_convidar_para(&permissoes, perfil))
        .collect();

    Ok(inertia::render("Usuarios/Index", props! { pessoas, convites, perfis }))
}

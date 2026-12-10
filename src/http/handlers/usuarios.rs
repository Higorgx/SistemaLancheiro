//! Pessoas da loja e convites pendentes (RF-19). Proprietário vê tudo; Gerente, para convidar vendedor.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Request;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};
use serde::Serialize;

use crate::acesso::{autorizar, exigir, loja_ativa, perfil_na_loja};
use crate::convites::{PerfilConvidavel, perfil_da_loja};
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::{em_loja, na_plataforma};

#[derive(Debug, Serialize, db::FromRow)]
struct Vinculo {
    id: i64,
    usuario_id: i64,
    perfil_id: i64,
    chave: Option<String>,
    perfil: String,
    ativo: bool,
}

#[derive(Debug, Serialize, db::FromRow)]
struct ConvitePendente {
    id: i64,
    email: String,
    perfil: String,
    expira_em: laravel::time::Timestamp,
    reenvio_em: laravel::time::Timestamp,
}

#[derive(Debug, Serialize)]
struct Pessoa {
    vinculo_id: i64,
    perfil_id: i64,
    /// Quem está vendo pode mudar o perfil ou desativar esta pessoa (H23 CA3).
    editavel: bool,
    nome: String,
    email: String,
    perfil: String,
    ativo: bool,
}

/// Perfis que esta pessoa pode dar num convite ou numa troca: Gerente só dá Vendedor (H20 CA4).
pub fn pode_convidar_para(permissoes: &[Permissao], perfil: &PerfilConvidavel) -> bool {
    pode_editar(permissoes, perfil.chave.as_deref())
}

/// Vendedor é gerido por quem gerencia vendedores; qualquer outro perfil, só pelo Proprietário.
pub fn pode_editar(permissoes: &[Permissao], chave_do_perfil: Option<&str>) -> bool {
    if chave_do_perfil == Some("vendedor") {
        permissoes.contains(&Permissao::VendedoresGerenciar)
    } else {
        permissoes.contains(&Permissao::UsuariosGerenciar)
    }
}

#[laravel::input]
pub struct AlterarVinculo {
    #[validate(required.message("Escolha o perfil."))]
    perfil_id: i64,
    ativo: bool,
}

impl ValidatesRequest for AlterarVinculo {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::VendedoresGerenciar).await
    }
}

/// Muda o perfil ou desativa o vínculo de uma pessoa (H23 CA1). A loja nunca fica sem Proprietário
/// ativo (RN-02): os vínculos de proprietário ficam travados até o fim da transação.
pub async fn update(
    usuario: Authenticated<User>,
    Params(vinculo_id): Params<i64>,
    Valid(alteracao): Valid<AlterarVinculo>,
) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    let permissoes = perfil_na_loja(loja, usuario.id as i64)
        .await?
        .map(|perfil| perfil.permissoes())
        .unwrap_or_default();
    let Some(novo_perfil) = perfil_da_loja(loja, alteracao.perfil_id).await? else {
        invalid!(perfil_id => "Escolha um perfil desta loja.");
    };
    let (perfil_id, ativo) = (novo_perfil.id, alteracao.ativo);
    // Reativar conta como pessoa nova no limite do plano (H152 CA3); quem já está ativo não conta.
    let ja_ativo = em_loja(loja, async |tx| {
        db::query!(tx, "SELECT ativo FROM vinculos_loja_usuario WHERE id = {vinculo_id}")
            .scalar::<bool>()
            .await
    })
    .await?
    .unwrap_or(false);
    if ativo
        && !ja_ativo
        && let Some(motivo) = crate::plataforma::funcionalidades::vaga_para_pessoa(loja).await?
    {
        invalid!(ativo => motivo);
    }

    let resultado = em_loja(loja, async |tx| {
        let atual = db::query!(
            tx,
            "SELECT p.chave FROM vinculos_loja_usuario v JOIN perfis p ON p.id = v.perfil_id
             WHERE v.id = {vinculo_id}"
        )
        .select_as::<(Option<String>,)>()
        .await?
        .into_iter()
        .next();
        let Some((chave_atual,)) = atual else {
            return Ok(Err(laravel::abort(404)));
        };
        if !pode_editar(&permissoes, chave_atual.as_deref()) || !pode_convidar_para(&permissoes, &novo_perfil) {
            return Ok(Err(laravel::abort(403)));
        }

        let deixa_de_ser_dono = chave_atual.as_deref() == Some("proprietario")
            && (novo_perfil.chave.as_deref() != Some("proprietario") || !ativo);
        if deixa_de_ser_dono {
            let donos = db::query!(
                tx,
                "SELECT v.id FROM vinculos_loja_usuario v JOIN perfis p ON p.id = v.perfil_id
                 WHERE p.chave = 'proprietario' AND v.ativo FOR UPDATE OF v"
            )
            .select_as::<(i64,)>()
            .await?;
            if donos.iter().all(|(id,)| *id == vinculo_id) {
                return Ok(Ok(false));
            }
        }

        db::query!(
            tx,
            "UPDATE vinculos_loja_usuario SET perfil_id = {perfil_id}, ativo = {ativo}, updated_at = now()
             WHERE id = {vinculo_id}"
        )
        .update()
        .await?;
        Ok(Ok(true))
    })
    .await?;

    if !resultado? {
        invalid!(perfil_id => "A loja precisa de pelo menos um Proprietário ativo.");
    }
    inertia::flash("aviso", "Pessoa atualizada.")?;
    Ok(redirect!(index))
}

pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::VendedoresGerenciar).await?;
    let loja = loja_ativa()?;
    let permissoes = perfil_na_loja(loja, usuario.id as i64)
        .await?
        .map(|perfil| perfil.permissoes())
        .unwrap_or_default();

    let intervalo = format!("{} minutes", crate::convites::INTERVALO_DE_REENVIO_EM_MINUTOS);
    let (vinculos, convites, perfis) = em_loja(loja, async |tx| {
        let vinculos = db::query!(
            tx,
            "SELECT v.id, v.usuario_id, v.perfil_id, p.chave, p.nome AS perfil, v.ativo
             FROM vinculos_loja_usuario v JOIN perfis p ON p.id = v.perfil_id
             JOIN users u ON u.id = v.usuario_id
             WHERE NOT u.tecnico ORDER BY v.id"
        )
        .select_as::<Vinculo>()
        .await?;
        let convites = db::query!(
            tx,
            "SELECT c.id, c.email, p.nome AS perfil, c.expira_em,
                    c.updated_at + {intervalo}::interval AS reenvio_em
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
                vinculo_id: vinculo.id,
                perfil_id: vinculo.perfil_id,
                editavel: pode_editar(&permissoes, vinculo.chave.as_deref()),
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

//! Lojas do usuário logado e loja ativa da requisição (RN-01, RF-19).

use laravel::db;
use laravel::str::Uuid;
use serde::{Deserialize, Serialize};

use crate::models::User;
use crate::permissoes::{Permissao, da_lista, da_matriz};
use crate::tenant::{em_loja, na_plataforma};

/// Chave da sessão com o id da loja escolhida.
pub const SESSAO_LOJA: &str = "loja_id";
const CONTEXTO_LOJA: &str = "loja_ativa";

#[derive(Debug, Clone, Serialize, Deserialize, db::FromRow)]
pub struct LojaResumo {
    pub id: i64,
    pub nome: String,
    pub public_id: Uuid,
}

/// Lojas em que o usuário tem vínculo ativo, em ordem de nome.
pub async fn lojas_do_usuario(usuario_id: u64) -> laravel::Result<Vec<LojaResumo>> {
    let usuario_id = usuario_id as i64;
    na_plataforma(async |tx| {
        db::query!(
            tx,
            "SELECT l.id, l.nome, l.public_id
             FROM vinculos_loja_usuario v
             JOIN lojas l ON l.id = v.tenant_id
             JOIN users u ON u.id = v.usuario_id
             WHERE v.usuario_id = {usuario_id} AND v.ativo AND NOT u.tecnico
             ORDER BY l.nome, l.id"
        )
        .select_as::<LojaResumo>()
        .await
    })
    .await
}

/// Guarda a loja ativa da requisição, já conferida contra os vínculos do usuário.
pub fn definir_loja_ativa(loja: &LojaResumo) {
    laravel::context::add_hidden(CONTEXTO_LOJA, loja.id);
}

/// Loja ativa da requisição. Só existe nas rotas protegidas por `exigir_loja`.
pub fn loja_ativa() -> laravel::Result<i64> {
    laravel::context::get_hidden::<i64>(CONTEXTO_LOJA).ok_or_else(|| laravel::abort(404))
}

/// Perfil da pessoa numa loja: a chave decide o que ela pode abrir (matriz de permissões em
/// docs/requisitos.md); o nome aparece no menu da pessoa.
#[derive(Debug, Clone, Serialize, db::FromRow)]
pub struct PerfilNaLoja {
    /// Vazio em perfil criado pela loja; só os quatro perfis de fábrica têm chave.
    pub chave: Option<String>,
    pub nome: String,
    /// Só vale em perfil criado pela loja (H22).
    #[serde(skip)]
    #[db(json)]
    pub permissoes_proprias: Vec<String>,
    /// Desconto máximo em %, quando o perfil tem limite (RN-04).
    pub limite_desconto: Option<i16>,
}

pub async fn perfil_na_loja(loja: i64, usuario_id: i64) -> laravel::Result<Option<PerfilNaLoja>> {
    // Sessão de suporte (H155): a pessoa da equipe vê como o proprietário; a escrita já foi
    // recusada em `exigir_loja`. Só vale para ela mesma, nunca para quem ela indicar.
    if let Some(suporte) = crate::plataforma::suporte::atual()
        && suporte.usuario_id == usuario_id
        && suporte.loja.id == loja
    {
        return Ok(Some(PerfilNaLoja {
            chave: Some("proprietario".into()),
            nome: "Suporte do Lancheiro".into(),
            permissoes_proprias: Vec::new(),
            limite_desconto: None,
        }));
    }
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT p.chave, p.nome, p.permissoes AS permissoes_proprias, p.limite_desconto
             FROM vinculos_loja_usuario v JOIN perfis p ON p.id = v.perfil_id
             JOIN users u ON u.id = v.usuario_id
             WHERE v.usuario_id = {usuario_id} AND v.ativo AND NOT u.tecnico"
        )
        .select_as::<PerfilNaLoja>()
        .await
        .map(|perfis| perfis.into_iter().next())
    })
    .await
}

impl PerfilNaLoja {
    /// Perfil padrão segue a matriz; perfil criado pela loja, a lista dele (H22).
    pub fn permissoes(&self) -> Vec<Permissao> {
        match self.chave.as_deref() {
            Some(chave) => da_matriz(chave).to_vec(),
            None => da_lista(&self.permissoes_proprias),
        }
    }

    /// Proprietário e Gerente operam qualquer caixa da loja; os outros, só o que abriram (matriz:
    /// "Caixa: apenas caixa atribuído"; H40, D-36).
    pub fn opera_qualquer_caixa(&self) -> bool {
        matches!(self.chave.as_deref(), Some("proprietario" | "gerente"))
    }
}

/// Único ponto de verificação de permissão (H19 CA2): 403 sem dados se o perfil da pessoa na loja
/// ativa não tiver `permissao`.
pub async fn exigir(usuario_id: u64, permissao: Permissao) -> laravel::Result<()> {
    let perfil = perfil_na_loja(loja_ativa()?, usuario_id as i64).await?;
    if perfil.is_some_and(|perfil| perfil.permissoes().contains(&permissao)) {
        Ok(())
    } else {
        Err(laravel::abort(403))
    }
}

/// `exigir` para o `authorize` de um formulário, que roda antes da validação.
pub async fn autorizar(request: &laravel::http::Request, permissao: Permissao) -> laravel::Result<bool> {
    let usuario = request.user::<User>().await?.ok_or_else(|| laravel::abort(401))?;
    exigir(usuario.id, permissao).await?;
    Ok(true)
}

/// Módulos ligados na loja: a escolha do dono, desligada onde a plataforma bloqueia (plano,
/// exceção, interruptor geral ou assinatura suspensa; H152). Loja sem configuração tem tudo
/// desligado.
pub async fn modulos(loja: i64) -> laravel::Result<crate::models::Modulos> {
    let escolhidos = em_loja(loja, async |_| crate::models::ConfiguracaoLoja::query().first().await)
        .await?
        .map(|configuracao| configuracao.modulos)
        .unwrap_or_default();
    crate::plataforma::funcionalidades::regras(loja)
        .await?
        .aplicar(escolhidos)
}

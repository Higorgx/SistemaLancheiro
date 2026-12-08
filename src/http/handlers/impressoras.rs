//! Impressoras e pontos de impressão (H41, RF-06 CA1 e CA3, RN-14). Área própria: Proprietário e
//! Gerente editam; isso não dá acesso à configuração geral da loja.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Request;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};
use serde::Serialize;

use crate::acesso::{autorizar, exigir, loja_ativa};
use crate::http::handlers::estacoes::Estacao;
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[derive(Debug, Serialize, db::FromRow)]
pub struct Impressora {
    pub id: i64,
    pub nome: String,
    pub conexao: String,
    pub endereco: String,
    pub largura_mm: i16,
}

#[derive(Debug, Serialize, db::FromRow)]
pub struct Ponto {
    pub ponto: String,
    pub impressora_id: i64,
}

#[derive(Debug, Serialize, db::FromRow)]
pub struct AgenteAtivo {
    pub id: i64,
    pub nome: String,
    pub ultimo_contato: Option<String>,
}

#[derive(Debug, Serialize, db::FromRow)]
pub struct CategoriaComEstacao {
    pub id: i64,
    pub nome: String,
    pub estacao_id: Option<i64>,
}

#[laravel::input]
pub struct DadosDaImpressora {
    #[validate(required.message("Informe o nome."), max_length(60).message("Use no máximo 60 caracteres."))]
    nome: String,
    #[validate(
        required.message("Escolha a conexão."),
        one_of("usb", "rede").message("Escolha USB ou rede.")
    )]
    conexao: String,
    #[validate(
        required.message("Informe o endereço: a porta USB ou o IP da impressora."),
        max_length(120).message("Use no máximo 120 caracteres.")
    )]
    endereco: String,
    #[validate(required.message("Escolha a largura do papel."))]
    largura_mm: i16,
}

impl ValidatesRequest for DadosDaImpressora {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::Impressoras).await
    }
}

pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::Impressoras).await?;
    let loja = loja_ativa()?;
    let (impressoras, pontos, documentos_ativos, estacoes, categorias, separar_por_estacao) =
        em_loja(loja, async |tx| {
            let impressoras = db::query!(
                tx,
                "SELECT id, nome, conexao, endereco, largura_mm FROM impressoras ORDER BY nome"
            )
            .select_as::<Impressora>()
            .await?;
            let pontos = db::query!(
                tx,
                "SELECT ponto, impressora_id FROM pontos_de_impressao ORDER BY ponto"
            )
            .select_as::<Ponto>()
            .await?;
            let documentos_ativos = db::query!(tx, "SELECT documento FROM documentos_ativos ORDER BY documento")
                .select_as::<(String,)>()
                .await?
                .into_iter()
                .map(|(documento,)| documento)
                .collect::<Vec<_>>();
            let estacoes = db::query!(
                tx,
                "SELECT id, nome, impressora_id, padrao FROM estacoes ORDER BY padrao DESC, nome"
            )
            .select_as::<Estacao>()
            .await?;
            let categorias = db::query!(tx, "SELECT id, nome, estacao_id FROM categorias ORDER BY ordem, nome")
                .select_as::<CategoriaComEstacao>()
                .await?;
            let separar_por_estacao = db::query!(tx, "SELECT separar_por_estacao FROM configuracoes_loja")
                .scalar::<bool>()
                .await?
                .unwrap_or(false);
            Ok((
                impressoras,
                pontos,
                documentos_ativos,
                estacoes,
                categorias,
                separar_por_estacao,
            ))
        })
        .await?;
    let segredo_do_agente = em_loja(loja, async |tx| {
        db::query!(tx, "SELECT segredo_do_agente FROM configuracoes_loja")
            .scalar::<String>()
            .await
    })
    .await?;
    let agentes = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT id, nome, to_char(ultimo_contato_em AT TIME ZONE 'America/Sao_Paulo', 'DD/MM HH24:MI') AS ultimo_contato
             FROM agentes_impressao WHERE revogado_em IS NULL ORDER BY nome, id"
        )
        .select_as::<AgenteAtivo>()
        .await
    })
    .await?;
    let documentos_futuros: std::collections::BTreeMap<_, _> =
        crate::impressao::DOCUMENTOS_FUTUROS.into_iter().collect();
    Ok(inertia::render(
        "Impressoras/Index",
        props! { impressoras, pontos, documentos_ativos, documentos_futuros, estacoes, categorias, separar_por_estacao, agentes, segredo_do_agente },
    ))
}

fn limpo(dados: &DadosDaImpressora) -> laravel::Result<(String, String)> {
    if !matches!(dados.largura_mm, 58 | 80) {
        invalid!(largura_mm => "A largura é 58 ou 80 mm.");
    }
    Ok((dados.nome.trim().to_string(), dados.endereco.trim().to_string()))
}

pub async fn store(Valid(dados): Valid<DadosDaImpressora>) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    let (nome, endereco) = limpo(&dados)?;
    let (conexao, largura) = (dados.conexao, dados.largura_mm);
    let criada = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "INSERT INTO impressoras (tenant_id, nome, conexao, endereco, largura_mm, created_at, updated_at)
             VALUES ({loja}, {nome}, {conexao}, {endereco}, {largura}, now(), now())"
        )
        .insert()
        .await
    })
    .await;
    match criada {
        Err(erro) if db::is_unique_violation(&erro) => invalid!(nome => "Já existe uma impressora com esse nome."),
        resultado => resultado?,
    };
    inertia::flash("aviso", format!("Impressora {nome} cadastrada."))?;
    Ok(redirect!(index))
}

pub async fn update(Params(id): Params<i64>, Valid(dados): Valid<DadosDaImpressora>) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    let (nome, endereco) = limpo(&dados)?;
    let (conexao, largura) = (dados.conexao, dados.largura_mm);
    let alteradas = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE impressoras SET nome = {nome}, conexao = {conexao}, endereco = {endereco},
                 largura_mm = {largura}, updated_at = now()
             WHERE id = {id}"
        )
        .update()
        .await
    })
    .await;
    let alteradas = match alteradas {
        Err(erro) if db::is_unique_violation(&erro) => invalid!(nome => "Já existe uma impressora com esse nome."),
        resultado => resultado?,
    };
    if alteradas == 0 {
        laravel::abort!(404);
    }
    inertia::flash("aviso", "Impressora salva.")?;
    Ok(redirect!(index))
}

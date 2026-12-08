//! Grupos de opções de um produto, salvos junto com as opções (H28, RF-03, D-31).

use laravel::db::{self, AnyTransaction};
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};

use crate::acesso::{autorizar, exigir, loja_ativa};
use crate::catalogo::{self, GrupoParaConferir};
use crate::http::handlers::produtos;
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;
use laravel::auth::Authenticated;

#[laravel::input]
pub struct DadosDoGrupo {
    #[validate(
        required.message("Informe o nome do grupo."),
        max_length(60).message("Use no máximo 60 caracteres.")
    )]
    nome: String,
    #[validate(min_value(0).message("O mínimo não pode ser negativo."))]
    minimo: i16,
    #[validate(min_value(1).message("O máximo é pelo menos 1."))]
    maximo: i16,
    #[validate(max_items(30).message("Use no máximo 30 opções."))]
    opcoes: Option<Vec<DadosDaOpcao>>,
}

#[laravel::input]
pub struct DadosDaOpcao {
    /// Opção que já existe; vazio cria uma nova.
    id: Option<i64>,
    #[validate(
        required.message("Informe o nome da opção."),
        max_length(60).message("Use no máximo 60 caracteres.")
    )]
    nome: String,
    #[validate(min_value(0).message("O preço não pode ser negativo."))]
    preco_centavos: i64,
}

impl ValidatesRequest for DadosDoGrupo {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::ProdutosEditar).await
    }
}

enum Recusa {
    NaoAchou,
    /// Produto disponível não fica com grupo inválido (D-31).
    Invalido(String),
    NomeRepetido,
}

impl DadosDoGrupo {
    fn para_conferir(&self) -> GrupoParaConferir {
        GrupoParaConferir {
            nome: self.nome.trim().to_string(),
            minimo: self.minimo,
            maximo: self.maximo,
            opcoes: self.opcoes.as_ref().map_or(0, Vec::len),
        }
    }
}

/// Grava as opções do grupo: atualiza as que vieram com id, cria as novas e apaga as que saíram.
async fn gravar_opcoes(
    tx: &mut AnyTransaction<'_>,
    loja: i64,
    grupo_id: i64,
    opcoes: &[DadosDaOpcao],
) -> laravel::Result<()> {
    let mantidas: Vec<i64> = opcoes.iter().filter_map(|opcao| opcao.id).collect();
    let mantidas = serde_json::to_string(&mantidas)?;
    db::query!(
        tx,
        "DELETE FROM opcoes WHERE grupo_id = {grupo_id}
         AND id NOT IN (SELECT jsonb_array_elements_text(CAST({mantidas} AS jsonb))::bigint)"
    )
    .delete()
    .await?;
    for (ordem, opcao) in opcoes.iter().enumerate() {
        let (ordem, nome, preco) = (ordem as i32, opcao.nome.trim().to_string(), opcao.preco_centavos);
        match opcao.id {
            Some(id) => {
                db::query!(
                    tx,
                    "UPDATE opcoes SET nome = {nome}, preco_centavos = {preco}, ordem = {ordem}, updated_at = now()
                     WHERE id = {id} AND grupo_id = {grupo_id}"
                )
                .update()
                .await?;
            }
            None => {
                db::query!(
                    tx,
                    "INSERT INTO opcoes (tenant_id, grupo_id, nome, preco_centavos, ordem, created_at, updated_at)
                     VALUES ({loja}, {grupo_id}, {nome}, {preco}, {ordem}, now(), now())"
                )
                .insert()
                .await?;
            }
        }
    }
    Ok(())
}

fn recusar(recusa: Recusa) -> laravel::Result<Redirect> {
    match recusa {
        Recusa::NaoAchou => laravel::abort!(404),
        Recusa::Invalido(motivo) => invalid!(minimo => format!(
            "O produto está disponível e ficaria com este grupo inválido. {motivo} Corrija ou deixe o produto indisponível antes."
        )),
        Recusa::NomeRepetido => invalid!(nome => "Este produto já tem um grupo com esse nome."),
    }
}

pub async fn store(Params(produto_id): Params<i64>, Valid(dados): Valid<DadosDoGrupo>) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    let resultado = em_loja(loja, async |tx| {
        let disponivel = db::query!(tx, "SELECT disponivel FROM produtos WHERE id = {produto_id}")
            .scalar::<bool>()
            .await?;
        let Some(disponivel) = disponivel else {
            return Ok(Err(Recusa::NaoAchou));
        };
        if disponivel && let Some(motivo) = catalogo::problemas(&[dados.para_conferir()]).into_iter().next() {
            return Ok(Err(Recusa::Invalido(motivo)));
        }
        let (nome, minimo, maximo) = (dados.nome.trim().to_string(), dados.minimo, dados.maximo);
        let grupo_id = db::query!(
            tx,
            "INSERT INTO grupos_de_opcoes (tenant_id, produto_id, nome, minimo, maximo, ordem, created_at, updated_at)
             VALUES ({loja}, {produto_id}, {nome}, {minimo}, {maximo},
                     (SELECT coalesce(max(ordem) + 1, 0) FROM grupos_de_opcoes WHERE produto_id = {produto_id}), now(), now())
             RETURNING id"
        )
        .scalar::<i64>()
        .await?
        .ok_or_else(|| laravel::Error::msg("grupo sem id"))?;
        gravar_opcoes(tx, loja, grupo_id, dados.opcoes.as_deref().unwrap_or_default()).await?;
        Ok(Ok(()))
    })
    .await;
    match resultado {
        Err(erro) if db::is_unique_violation(&erro) => return recusar(Recusa::NomeRepetido),
        Err(erro) => return Err(erro),
        Ok(Err(recusa)) => return recusar(recusa),
        Ok(Ok(())) => {}
    }

    inertia::flash("aviso", format!("Grupo {} criado.", dados.nome.trim()))?;
    Ok(redirect!(produtos::edit, produto_id))
}

pub async fn update(Params(grupo_id): Params<i64>, Valid(dados): Valid<DadosDoGrupo>) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    let resultado = em_loja(loja, async |tx| {
        let linha = db::query!(
            tx,
            "SELECT g.produto_id, p.disponivel FROM grupos_de_opcoes g JOIN produtos p ON p.id = g.produto_id
             WHERE g.id = {grupo_id}"
        )
        .select()
        .await?;
        let Some(linha) = linha.first() else {
            return Ok(Err(Recusa::NaoAchou));
        };
        let (produto_id, disponivel) = (
            linha.try_get::<i64>("produto_id")?,
            linha.try_get::<bool>("disponivel")?,
        );
        if disponivel && let Some(motivo) = catalogo::problemas(&[dados.para_conferir()]).into_iter().next() {
            return Ok(Err(Recusa::Invalido(motivo)));
        }
        let (nome, minimo, maximo) = (dados.nome.trim().to_string(), dados.minimo, dados.maximo);
        db::query!(
            tx,
            "UPDATE grupos_de_opcoes SET nome = {nome}, minimo = {minimo}, maximo = {maximo}, updated_at = now()
             WHERE id = {grupo_id} AND tenant_id = {loja}"
        )
        .update()
        .await?;
        gravar_opcoes(tx, loja, grupo_id, dados.opcoes.as_deref().unwrap_or_default()).await?;
        Ok(Ok(produto_id))
    })
    .await;
    let produto_id = match resultado {
        Err(erro) if db::is_unique_violation(&erro) => return recusar(Recusa::NomeRepetido),
        Err(erro) => return Err(erro),
        Ok(Err(recusa)) => return recusar(recusa),
        Ok(Ok(produto_id)) => produto_id,
    };

    inertia::flash("aviso", format!("Grupo {} salvo.", dados.nome.trim()))?;
    Ok(redirect!(produtos::edit, produto_id))
}

/// Tirar um grupo nunca deixa o produto inválido.
pub async fn destroy(usuario: Authenticated<User>, Params(grupo_id): Params<i64>) -> laravel::Result<Redirect> {
    exigir(usuario.id, Permissao::ProdutosEditar).await?;
    let loja = loja_ativa()?;
    let produto_id = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "DELETE FROM grupos_de_opcoes WHERE id = {grupo_id} AND tenant_id = {loja} RETURNING produto_id"
        )
        .scalar::<i64>()
        .await
    })
    .await?;
    let Some(produto_id) = produto_id else {
        laravel::abort!(404);
    };

    inertia::flash("aviso", "Grupo excluído.")?;
    Ok(redirect!(produtos::edit, produto_id))
}

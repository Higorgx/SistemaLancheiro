//! Produtos com categoria, preço e disponibilidade (H27, RF-12 CA1).

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Request;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};
use serde::Serialize;

use crate::acesso::{autorizar, exigir, loja_ativa, perfil_na_loja};
use crate::catalogo;
use crate::http::handlers::categorias::Categoria;
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[derive(Debug, Serialize, db::FromRow)]
struct Produto {
    id: i64,
    categoria_id: i64,
    nome: String,
    preco_centavos: i64,
    disponivel: bool,
    combo: bool,
    ingredientes: Option<String>,
    foto_url: Option<String>,
}

/// Produto na tela de edição: com ingredientes e a foto.
#[derive(Debug, Serialize, db::FromRow)]
struct ProdutoEditado {
    id: i64,
    categoria_id: i64,
    nome: String,
    preco_centavos: i64,
    disponivel: bool,
    combo: bool,
    ingredientes: Option<String>,
    foto_url: Option<String>,
}

#[laravel::input]
pub struct DadosDoProduto {
    #[validate(required.message("Escolha a categoria."))]
    categoria_id: i64,
    #[validate(
        required.message("Informe o nome do produto."),
        max_length(120).message("Use no máximo 120 caracteres.")
    )]
    nome: String,
    #[validate(
        required.message("Informe o preço."),
        min_value(0).message("O preço não pode ser negativo.")
    )]
    preco_centavos: i64,
    disponivel: bool,
    /// O que vai no lanche, como o cliente lê no cardápio: "Pão, carne 150 g, queijo".
    #[validate(max_length(300).message("Use no máximo 300 caracteres."))]
    ingredientes: Option<String>,
    /// Só vale ao criar: o produto nasce combo ou não (D-32).
    combo: Option<bool>,
}

#[derive(Debug, Serialize, serde::Deserialize)]
struct Opcao {
    id: i64,
    nome: String,
    preco_centavos: i64,
    /// Produto que a opção põe no combo; vazio em opção de produto comum.
    produto_id: Option<i64>,
}

#[derive(Debug, Serialize, db::FromRow)]
struct ItemDoCombo {
    produto_id: i64,
    nome: String,
    quantidade: i16,
}

#[derive(Debug, Serialize, db::FromRow)]
struct ProdutoParaCombo {
    id: i64,
    nome: String,
    preco_centavos: i64,
}

#[derive(Debug, Serialize, db::FromRow)]
struct Grupo {
    id: i64,
    nome: String,
    minimo: i16,
    maximo: i16,
    #[db(json)]
    opcoes: Vec<Opcao>,
}

impl ValidatesRequest for DadosDoProduto {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::ProdutosEditar).await
    }
}

pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::ProdutosVer).await?;
    let loja = loja_ativa()?;
    let (produtos, categorias) = em_loja(loja, async |tx| {
        let produtos = db::query!(
            tx,
            "SELECT p.id, p.categoria_id, p.nome, p.preco_centavos, p.disponivel, p.combo, p.ingredientes,
                    '/storage/' || p.foto AS foto_url
             FROM produtos p JOIN categorias c ON c.id = p.categoria_id
             ORDER BY c.ordem, c.id, p.nome"
        )
        .select_as::<Produto>()
        .await?;
        let categorias = db::query!(tx, "SELECT id, nome, ordem FROM categorias ORDER BY ordem, id")
            .select_as::<Categoria>()
            .await?;
        Ok((produtos, categorias))
    })
    .await?;
    let pode_editar = perfil_na_loja(loja, usuario.id as i64)
        .await?
        .is_some_and(|perfil| perfil.permissoes().contains(&Permissao::ProdutosEditar));

    Ok(inertia::render(
        "Produtos/Index",
        props! { produtos, categorias, pode_editar },
    ))
}

pub async fn store(Valid(novo): Valid<DadosDoProduto>) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    let nome = novo.nome.trim().to_string();
    let combo = novo.combo.unwrap_or(false);
    let ingredientes = texto_ou_nada(novo.ingredientes);
    // Combo nasce indisponível: sem itens ele não pode ser vendido (D-32).
    let (categoria, preco, disponivel) = (novo.categoria_id, novo.preco_centavos, novo.disponivel && !combo);
    let criado = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "INSERT INTO produtos (tenant_id, categoria_id, nome, preco_centavos, disponivel, combo, ingredientes,
                                   created_at, updated_at)
             VALUES ({loja}, {categoria}, {nome}, {preco}, {disponivel}, {combo}, {ingredientes}, now(), now())
             RETURNING id"
        )
        .scalar::<i64>()
        .await
    })
    .await;
    let criado = match criado {
        Err(erro) if db::is_unique_violation(&erro) => invalid!(nome => "Já existe um produto com esse nome."),
        // CA3: a chave composta (loja, categoria) recusa categoria de outra loja.
        Err(erro) if db::is_foreign_key_violation(&erro) => {
            invalid!(categoria_id => "Escolha uma categoria desta loja.")
        }
        resultado => resultado?,
    };

    if combo && let Some(id) = criado {
        inertia::flash(
            "aviso",
            format!("Combo {nome} criado. Monte os itens e deixe disponível."),
        )?;
        return Ok(redirect!(edit, id));
    }
    inertia::flash("aviso", format!("Produto {nome} criado."))?;
    Ok(redirect!(index))
}

/// Produto com os grupos de opções (docs/design.md 6.3) e o que impede publicá-lo (H28 CA3).
#[derive(Debug, Serialize, db::FromRow)]
pub struct ItemDaFicha {
    pub produto_id: Option<i64>,
    pub opcao_id: Option<i64>,
    pub insumo_id: i64,
    pub quantidade_milesimos: i64,
}

#[derive(Debug, Serialize, db::FromRow)]
pub struct InsumoParaFicha {
    pub id: i64,
    pub nome: String,
    pub unidade: String,
}

pub async fn edit(usuario: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::ProdutosEditar).await?;
    let loja = loja_ativa()?;
    let encontrado = em_loja(loja, async |tx| {
        let produto = db::query!(
            tx,
            "SELECT id, categoria_id, nome, preco_centavos, disponivel, combo, ingredientes,
                    '/storage/' || foto AS foto_url
             FROM produtos WHERE id = {id}"
        )
        .select_as::<ProdutoEditado>()
        .await?
        .into_iter()
        .next();
        let Some(produto) = produto else {
            return Ok(None);
        };
        let categorias = db::query!(tx, "SELECT id, nome, ordem FROM categorias ORDER BY ordem, id")
            .select_as::<Categoria>()
            .await?;
        let grupos = db::query!(
            tx,
            "SELECT g.id, g.nome, g.minimo, g.maximo,
                    coalesce((SELECT jsonb_agg(jsonb_build_object('id', o.id, 'nome', o.nome, 'preco_centavos', o.preco_centavos, 'produto_id', o.produto_id)
                                               ORDER BY o.ordem, o.id)
                              FROM opcoes o WHERE o.grupo_id = g.id), '[]') AS opcoes
             FROM grupos_de_opcoes g WHERE g.produto_id = {id} ORDER BY g.ordem, g.id"
        )
        .select_as::<Grupo>()
        .await?;
        let problemas = catalogo::problemas_do_produto(tx, id).await?;
        // Combo: itens fixos e produtos que podem entrar nele (combo não entra em combo).
        let itens = db::query!(
            tx,
            "SELECT i.produto_id, p.nome, i.quantidade FROM itens_do_combo i JOIN produtos p ON p.id = i.produto_id
             WHERE i.combo_id = {id} ORDER BY i.ordem, i.id"
        )
        .select_as::<ItemDoCombo>()
        .await?;
        let produtos = db::query!(
            tx,
            "SELECT id, nome, preco_centavos FROM produtos WHERE NOT combo ORDER BY nome"
        )
        .select_as::<ProdutoParaCombo>()
        .await?;
        // Ficha técnica do produto e das opções dele (H52), com os insumos para escolher.
        let fichas = db::query!(
            tx,
            "SELECT f.produto_id, f.opcao_id, f.insumo_id, (f.quantidade * 1000)::bigint AS quantidade_milesimos
             FROM itens_da_ficha f
             WHERE f.produto_id = {id}
                OR f.opcao_id IN (SELECT o.id FROM opcoes o JOIN grupos_de_opcoes g ON g.id = o.grupo_id
                                  WHERE g.produto_id = {id})
             ORDER BY f.id"
        )
        .select_as::<ItemDaFicha>()
        .await?;
        let insumos = db::query!(tx, "SELECT id, nome, unidade FROM insumos ORDER BY lower(nome), id")
            .select_as::<InsumoParaFicha>()
            .await?;
        Ok(Some((produto, categorias, grupos, problemas, itens, produtos, fichas, insumos)))
    })
    .await?;
    let Some((produto, categorias, grupos, problemas, itens, produtos, fichas, insumos)) = encontrado else {
        laravel::abort!(404);
    };
    let pode_editar_ficha = perfil_na_loja(loja, usuario.id as i64)
        .await?
        .is_some_and(|perfil| perfil.permissoes().contains(&Permissao::EstoqueEditar));

    Ok(inertia::render(
        "Produtos/Edit",
        props! { produto, categorias, grupos, problemas, itens, produtos, fichas, insumos, pode_editar_ficha },
    ))
}

pub async fn update(Params(id): Params<i64>, Valid(dados): Valid<DadosDoProduto>) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    let nome = dados.nome.trim().to_string();
    let (categoria, preco, disponivel) = (dados.categoria_id, dados.preco_centavos, dados.disponivel);
    let ingredientes = texto_ou_nada(dados.ingredientes);
    let alterados = em_loja(loja, async |tx| {
        // H28 CA3: produto com grupo inválido não fica disponível (D-31).
        if disponivel {
            let problemas = catalogo::problemas_do_produto(tx, id).await?;
            if !problemas.is_empty() {
                return Ok(Err(problemas.join(" ")));
            }
        }
        db::query!(
            tx,
            "UPDATE produtos SET categoria_id = {categoria}, nome = {nome}, preco_centavos = {preco},
                    disponivel = {disponivel}, ingredientes = {ingredientes}, updated_at = now()
             WHERE id = {id} AND tenant_id = {loja}"
        )
        .update()
        .await
        .map(Ok)
    })
    .await;
    let alterados = match alterados {
        Err(erro) if db::is_unique_violation(&erro) => invalid!(nome => "Já existe um produto com esse nome."),
        Err(erro) if db::is_foreign_key_violation(&erro) => {
            invalid!(categoria_id => "Escolha uma categoria desta loja.")
        }
        Ok(Err(problemas)) => invalid!(disponivel => format!("Para ficar disponível, corrija: {problemas}")),
        Ok(Ok(alterados)) => alterados,
        Err(erro) => return Err(erro),
    };
    if alterados == 0 {
        laravel::abort!(404);
    }

    inertia::flash("aviso", format!("Produto {nome} salvo."))?;
    Ok(redirect!(edit, id))
}

fn texto_ou_nada(texto: Option<String>) -> Option<String> {
    texto
        .map(|texto| texto.trim().to_string())
        .filter(|texto| !texto.is_empty())
}

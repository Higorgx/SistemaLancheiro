//! Catálogo versionado para o PDV guardar no aparelho (H30, RF-03 CA4, RF-23, D-07).

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::StatusCode;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::acesso::{exigir, loja_ativa};
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[laravel::query]
pub struct VersaoDoAparelho {
    /// Versão que o aparelho já tem; sem ela (ou inválida), o aparelho não tem catálogo nenhum.
    #[validate(min_value(0))]
    versao: Option<i64>,
}

#[derive(Debug, Serialize, db::FromRow)]
struct Categoria {
    id: i64,
    nome: String,
    ordem: i32,
}

#[derive(Debug, Serialize, db::FromRow)]
struct Produto {
    id: i64,
    categoria_id: i64,
    nome: String,
    preco_centavos: i64,
    disponivel: bool,
    combo: bool,
}

#[derive(Debug, Serialize, Deserialize)]
struct Opcao {
    id: i64,
    nome: String,
    preco_centavos: i64,
    produto_id: Option<i64>,
}

#[derive(Debug, Serialize, db::FromRow)]
struct Grupo {
    id: i64,
    produto_id: i64,
    nome: String,
    minimo: i16,
    maximo: i16,
    #[db(json)]
    opcoes: Vec<Opcao>,
}

#[derive(Debug, Serialize, db::FromRow)]
struct ItemDoCombo {
    combo_id: i64,
    produto_id: i64,
    quantidade: i16,
}

#[derive(Debug, Serialize)]
pub struct Catalogo {
    versao: i64,
    categorias: Vec<Categoria>,
    produtos: Vec<Produto>,
    grupos: Vec<Grupo>,
    itens_do_combo: Vec<ItemDoCombo>,
}

/// Catálogo inteiro quando a loja tem versão mais nova que a do aparelho; 204 quando não tem (CA2).
/// Tudo sai de uma transação da loja ativa: nada de outra loja entra (CA3).
pub async fn index(
    usuario: Authenticated<User>,
    Query(aparelho): Query<VersaoDoAparelho>,
) -> laravel::Result<Response> {
    exigir(usuario.id, Permissao::ProdutosVer).await?;
    let loja = loja_ativa()?;
    // Aparelho sem catálogo recebe o da loja mesmo na versão 0 (loja que nunca mudou o catálogo).
    let do_aparelho = aparelho.versao.unwrap_or(-1);

    let catalogo = em_loja(loja, async |tx| {
        let versao = db::query!(tx, "SELECT versao FROM versoes_do_catalogo")
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        if versao <= do_aparelho {
            return Ok(None);
        }
        let categorias = db::query!(tx, "SELECT id, nome, ordem FROM categorias ORDER BY ordem, id")
            .select_as::<Categoria>()
            .await?;
        let produtos = db::query!(
            tx,
            "SELECT id, categoria_id, nome, preco_centavos, disponivel, combo FROM produtos ORDER BY nome, id"
        )
        .select_as::<Produto>()
        .await?;
        let grupos = db::query!(
            tx,
            "SELECT g.id, g.produto_id, g.nome, g.minimo, g.maximo,
                    coalesce((SELECT jsonb_agg(jsonb_build_object('id', o.id, 'nome', o.nome,
                                               'preco_centavos', o.preco_centavos, 'produto_id', o.produto_id)
                                               ORDER BY o.ordem, o.id)
                              FROM opcoes o WHERE o.grupo_id = g.id), '[]') AS opcoes
             FROM grupos_de_opcoes g ORDER BY g.produto_id, g.ordem, g.id"
        )
        .select_as::<Grupo>()
        .await?;
        let itens_do_combo = db::query!(
            tx,
            "SELECT combo_id, produto_id, quantidade FROM itens_do_combo ORDER BY combo_id, ordem, id"
        )
        .select_as::<ItemDoCombo>()
        .await?;
        Ok(Some(Catalogo {
            versao,
            categorias,
            produtos,
            grupos,
            itens_do_combo,
        }))
    })
    .await?;

    Ok(match catalogo {
        Some(catalogo) => Json(catalogo).into_response(),
        None => StatusCode::NO_CONTENT.into_response(),
    })
}

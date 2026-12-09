//! Cardápio digital público (H64, RF-15): o link traz o identificador público da loja; o servidor
//! resolve a loja e lê só o catálogo publicado e disponível (arquitetura, isolamento).

use laravel::db;

use crate::catalogo::{self, Catalogo};
use crate::tenant::{em_loja, na_plataforma};

pub struct LojaDoCardapio {
    pub id: i64,
    pub nome: String,
}

/// Loja com o cardápio publicado. Identificador inexistente ou cardápio fechado: nenhuma.
pub async fn loja_publicada(public_id: &str) -> laravel::Result<Option<LojaDoCardapio>> {
    let public_id = public_id.to_string();
    let Some((id, nome)) = na_plataforma(async move |tx| {
        db::query!(tx, "SELECT id, nome FROM lojas WHERE public_id::text = {public_id}")
            .select_as::<(i64, String)>()
            .await
            .map(|linhas| linhas.into_iter().next())
    })
    .await?
    else {
        return Ok(None);
    };
    let publicado = em_loja(id, async |tx| {
        db::query!(tx, "SELECT cardapio_publicado FROM configuracoes_loja")
            .scalar::<bool>()
            .await
    })
    .await?
    .unwrap_or(false);
    Ok(publicado.then_some(LojaDoCardapio { id, nome }))
}

/// Catálogo da loja só com produtos disponíveis e as categorias que têm algum (CA2).
pub async fn catalogo_publico(loja: i64) -> laravel::Result<Catalogo> {
    let mut catalogo = em_loja(loja, async |tx| catalogo::atual(tx, 0).await).await?;
    catalogo.produtos.retain(|produto| produto.disponivel);
    let produtos: Vec<i64> = catalogo.produtos.iter().map(|produto| produto.id).collect();
    catalogo.grupos.retain(|grupo| produtos.contains(&grupo.produto_id));
    catalogo.itens_do_combo.retain(|item| produtos.contains(&item.combo_id));
    catalogo.categorias.retain(|categoria| {
        catalogo
            .produtos
            .iter()
            .any(|produto| produto.categoria_id == categoria.id)
    });
    Ok(catalogo)
}

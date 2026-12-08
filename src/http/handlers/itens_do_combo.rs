//! Itens fixos do combo (H29, RF-04 CA1, D-32): a lista inteira é salva de uma vez.

use laravel::db;
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};

use crate::acesso::{autorizar, loja_ativa};
use crate::catalogo;
use crate::http::handlers::produtos;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[laravel::input]
pub struct ItensDoCombo {
    #[validate(max_items(20).message("Use no máximo 20 itens."))]
    itens: Option<Vec<ItemDoCombo>>,
}

#[laravel::input]
pub struct ItemDoCombo {
    #[validate(required.message("Escolha o produto."))]
    produto_id: i64,
    #[validate(
        min_value(1).message("A quantidade vai de 1 a 99."),
        max_value(99).message("A quantidade vai de 1 a 99.")
    )]
    quantidade: i16,
}

impl ValidatesRequest for ItensDoCombo {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::ProdutosEditar).await
    }
}

enum Recusa {
    NaoAchou,
    NaoECombo,
    /// Produto de outra loja (invisível pela RLS) ou outro combo.
    ProdutoInvalido,
    /// Combo disponível não fica vazio (D-31, D-32).
    Invalido(String),
}

pub async fn update(Params(combo_id): Params<i64>, Valid(dados): Valid<ItensDoCombo>) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    let itens = dados.itens.unwrap_or_default();
    let resultado = em_loja(loja, async |tx| {
        let linha = db::query!(tx, "SELECT combo, disponivel FROM produtos WHERE id = {combo_id}")
            .select()
            .await?;
        let Some(linha) = linha.first() else {
            return Ok(Err(Recusa::NaoAchou));
        };
        if !linha.try_get::<bool>("combo")? {
            return Ok(Err(Recusa::NaoECombo));
        }
        let disponivel = linha.try_get::<bool>("disponivel")?;
        // Tudo conferido antes de escrever: recusa não deixa gravação pela metade.
        for item in &itens {
            let produto_id = item.produto_id;
            let pode_entrar = db::query!(tx, "SELECT NOT combo FROM produtos WHERE id = {produto_id}")
                .scalar::<bool>()
                .await?;
            if pode_entrar != Some(true) {
                return Ok(Err(Recusa::ProdutoInvalido));
            }
        }
        if disponivel && itens.is_empty() && catalogo::grupos_do_produto(tx, combo_id).await?.is_empty() {
            return Ok(Err(Recusa::Invalido(
                "O combo ficaria sem itens nem escolhas.".to_string(),
            )));
        }

        db::query!(tx, "DELETE FROM itens_do_combo WHERE combo_id = {combo_id}")
            .delete()
            .await?;
        for (ordem, item) in itens.iter().enumerate() {
            let (ordem, produto_id, quantidade) = (ordem as i32, item.produto_id, item.quantidade);
            db::query!(
                tx,
                "INSERT INTO itens_do_combo (tenant_id, combo_id, produto_id, quantidade, ordem, created_at, updated_at)
                 VALUES ({loja}, {combo_id}, {produto_id}, {quantidade}, {ordem}, now(), now())
                 ON CONFLICT (tenant_id, combo_id, produto_id)
                 DO UPDATE SET quantidade = itens_do_combo.quantidade + EXCLUDED.quantidade"
            )
            .insert()
            .await?;
        }
        Ok(Ok(()))
    })
    .await?;

    match resultado {
        Ok(()) => {}
        Err(Recusa::NaoAchou) => laravel::abort!(404),
        Err(Recusa::NaoECombo) => invalid!(itens => "Este produto não é um combo."),
        Err(Recusa::ProdutoInvalido) => invalid!(itens => "Escolha produtos desta loja que não sejam combos."),
        Err(Recusa::Invalido(motivo)) => {
            invalid!(itens => format!("{motivo} Deixe o combo indisponível antes de tirar todos os itens."))
        }
    }

    inertia::flash("aviso", "Itens do combo salvos.")?;
    Ok(redirect!(produtos::edit, combo_id))
}

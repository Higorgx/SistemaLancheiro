//! Ficha técnica do produto e da opção (H52, RF-13): cada linha é um insumo e a quantidade gasta por
//! unidade vendida. A lista inteira é salva de uma vez, como os itens do combo.

use laravel::db;
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};

use crate::acesso::{autorizar, loja_ativa};
use crate::estoque::milesimos;
use crate::http::handlers::produtos;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[laravel::input]
pub struct FichaTecnica {
    #[validate(max_items(50).message("Use no máximo 50 insumos."))]
    itens: Option<Vec<ItemDaFicha>>,
}

#[laravel::input]
pub struct ItemDaFicha {
    #[validate(required.message("Escolha o insumo."))]
    insumo_id: i64,
    #[validate(required.message("Informe a quantidade."))]
    quantidade: String,
}

impl ValidatesRequest for FichaTecnica {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::EstoqueEditar).await
    }
}

enum Dono {
    Produto(i64),
    Opcao(i64),
}

/// Ficha do produto: `PUT /produtos/{produto}/ficha-tecnica`.
pub async fn update(Params(produto): Params<i64>, Valid(dados): Valid<FichaTecnica>) -> laravel::Result<Redirect> {
    salvar(Dono::Produto(produto), dados).await?;
    Ok(redirect!(produtos::edit, produto))
}

/// Ficha da opção (adicional ou escolha): `PUT /opcoes/{opcao}/ficha-tecnica`.
pub async fn update_da_opcao(
    Params(opcao): Params<i64>,
    Valid(dados): Valid<FichaTecnica>,
) -> laravel::Result<Redirect> {
    let produto = salvar(Dono::Opcao(opcao), dados).await?;
    Ok(redirect!(produtos::edit, produto))
}

/// Grava a ficha e devolve o produto da página onde ela é editada.
async fn salvar(dono: Dono, dados: FichaTecnica) -> laravel::Result<i64> {
    let mut itens = Vec::new();
    for item in dados.itens.unwrap_or_default() {
        match milesimos(&item.quantidade) {
            Ok(0) => invalid!(itens => "A quantidade de cada insumo precisa ser maior que zero."),
            Ok(quantidade) => itens.push((item.insumo_id, quantidade)),
            Err(erro) => invalid!(itens => erro),
        }
    }
    let mut vistos: Vec<i64> = itens.iter().map(|(insumo, _)| *insumo).collect();
    vistos.sort_unstable();
    vistos.dedup();
    if vistos.len() != itens.len() {
        invalid!(itens => "Cada insumo entra uma vez na ficha; some as quantidades.");
    }

    let loja = loja_ativa()?;
    let (produto_id, opcao_id) = match dono {
        Dono::Produto(id) => (Some(id), None),
        Dono::Opcao(id) => (None, Some(id)),
    };
    let resultado = em_loja(loja, async |tx| {
        let pagina = match (produto_id, opcao_id) {
            (Some(id), _) => db::query!(tx, "SELECT id FROM produtos WHERE id = {id}")
                .scalar::<i64>()
                .await?,
            (_, Some(id)) => db::query!(
                tx,
                "SELECT g.produto_id FROM opcoes o JOIN grupos_de_opcoes g ON g.id = o.grupo_id WHERE o.id = {id}"
            )
            .scalar::<i64>()
            .await?,
            _ => None,
        };
        let Some(pagina) = pagina else {
            return Ok(Err(true));
        };
        for (insumo, _) in &itens {
            let existe = db::query!(tx, "SELECT EXISTS (SELECT 1 FROM insumos WHERE id = {insumo})")
                .scalar::<bool>()
                .await?;
            if existe != Some(true) {
                return Ok(Err(false));
            }
        }
        db::query!(
            tx,
            "DELETE FROM itens_da_ficha WHERE produto_id IS NOT DISTINCT FROM {produto_id}
             AND opcao_id IS NOT DISTINCT FROM {opcao_id}"
        )
        .delete()
        .await?;
        for (insumo, quantidade) in &itens {
            let (insumo, quantidade) = (*insumo, *quantidade);
            db::query!(
                tx,
                "INSERT INTO itens_da_ficha (tenant_id, produto_id, opcao_id, insumo_id, quantidade, created_at, updated_at)
                 VALUES ({loja}, {produto_id}, {opcao_id}, {insumo}, {quantidade}::numeric / 1000, now(), now())"
            )
            .insert()
            .await?;
        }
        Ok(Ok(pagina))
    })
    .await?;
    match resultado {
        Ok(pagina) => {
            inertia::flash("aviso", "Ficha técnica salva.")?;
            Ok(pagina)
        }
        Err(true) => laravel::abort!(404),
        Err(false) => invalid!(itens => "Escolha insumos desta loja."),
    }
}

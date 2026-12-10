//! Inventário (H57, RF-13 CA4): aberto com todos os insumos, recebe a contagem por item (pode ser
//! salva aos poucos) e, ao concluir (`conclusoes_de_inventario`), gera a diferença por item e ajusta
//! os saldos. Um aberto por loja (D-51).

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Request;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::{ValidatesRequest, invalid};
use serde::Serialize;

use crate::acesso::{autorizar, exigir, loja_ativa, perfil_na_loja};
use crate::estoque::milesimos;
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[derive(Debug, Serialize, db::FromRow)]
pub struct Inventario {
    pub id: i64,
    pub usuario: String,
    pub aberto_em: Timestamp,
    pub concluido_por: Option<String>,
    pub concluido_em: Option<Timestamp>,
    pub contados: i64,
    pub itens: i64,
}

#[derive(Debug, Serialize, db::FromRow)]
pub struct ItemDoInventario {
    pub id: i64,
    pub insumo: String,
    pub unidade: String,
    /// Saldo de agora no inventário aberto; o do momento da conclusão no concluído.
    pub saldo_milesimos: i64,
    pub contado_milesimos: Option<i64>,
    pub diferenca_milesimos: Option<i64>,
}

#[laravel::input]
pub struct Contagem {
    #[validate(max_items(1000).message("Use no máximo 1000 itens."))]
    itens: Option<Vec<ItemContado>>,
}

#[laravel::input]
pub struct ItemContado {
    #[validate(required.message("Item do inventário ausente."))]
    item_id: i64,
    /// Vazio: ainda não contado.
    contado: Option<String>,
}

impl ValidatesRequest for Contagem {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::EstoqueEditar).await
    }
}

/// Inventários da loja, do mais novo ao mais antigo; com `id`, só aquele.
async fn inventarios(loja: i64, id: Option<i64>) -> laravel::Result<Vec<Inventario>> {
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT n.id, u.name AS usuario, n.created_at AS aberto_em, c.name AS concluido_por, n.concluido_em,
                    (SELECT count(*) FROM itens_do_inventario i
                     WHERE i.inventario_id = n.id AND i.contado IS NOT NULL) AS contados,
                    (SELECT count(*) FROM itens_do_inventario i WHERE i.inventario_id = n.id) AS itens
             FROM inventarios n JOIN users u ON u.id = n.usuario_id LEFT JOIN users c ON c.id = n.concluido_por
             WHERE {id}::bigint IS NULL OR n.id = {id}
             ORDER BY n.id DESC LIMIT 50"
        )
        .select_as::<Inventario>()
        .await
    })
    .await
}

async fn pode_editar(usuario: &Authenticated<User>, loja: i64) -> laravel::Result<bool> {
    Ok(perfil_na_loja(loja, usuario.id as i64)
        .await?
        .is_some_and(|perfil| perfil.permissoes().contains(&Permissao::EstoqueEditar)))
}

pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::EstoqueVer).await?;
    let loja = loja_ativa()?;
    let pode_editar = pode_editar(&usuario, loja).await?;
    let inventarios = inventarios(loja, None).await?;
    let tem_insumos = em_loja(loja, async |tx| {
        db::query!(tx, "SELECT EXISTS (SELECT 1 FROM insumos)").scalar::<bool>().await
    })
    .await?
    .unwrap_or(false);
    Ok(inertia::render(
        "Inventarios/Index",
        props! { inventarios, pode_editar, tem_insumos },
    ))
}

/// Abre um inventário com todos os insumos da loja; se já há um aberto, leva a ele.
pub async fn store(usuario: Authenticated<User>) -> laravel::Result<Redirect> {
    exigir(usuario.id, Permissao::EstoqueEditar).await?;
    let (loja, usuario_id) = (loja_ativa()?, usuario.id as i64);
    let aberto = em_loja(loja, async |tx| {
        let aberto = db::query!(tx, "SELECT id FROM inventarios WHERE concluido_em IS NULL")
            .scalar::<i64>()
            .await?;
        if let Some(aberto) = aberto {
            return Ok(Err(aberto));
        }
        let id = db::query!(
            tx,
            "INSERT INTO inventarios (tenant_id, usuario_id, created_at, updated_at)
             VALUES ({loja}, {usuario_id}, now(), now()) RETURNING id"
        )
        .scalar::<i64>()
        .await?
        .ok_or_else(|| laravel::Error::msg("inventário sem id"))?;
        db::query!(
            tx,
            "INSERT INTO itens_do_inventario (tenant_id, inventario_id, insumo_id, created_at, updated_at)
             SELECT {loja}, {id}, id, now(), now() FROM insumos"
        )
        .insert()
        .await?;
        Ok(Ok(id))
    })
    .await?;
    match aberto {
        Ok(id) => {
            inertia::flash("aviso", "Inventário aberto. Conte cada insumo e conclua no fim.")?;
            Ok(redirect!(show, id))
        }
        Err(id) => {
            inertia::flash("aviso", "Já há um inventário aberto: continue a contagem dele.")?;
            Ok(redirect!(show, id))
        }
    }
}

pub async fn show(usuario: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::EstoqueVer).await?;
    let loja = loja_ativa()?;
    let pode_editar = pode_editar(&usuario, loja).await?;
    let inventario = inventarios(loja, Some(id)).await?.into_iter().next();
    let itens = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT i.id, s.nome AS insumo, s.unidade,
                    (coalesce(i.saldo_no_sistema, s.saldo) * 1000)::bigint AS saldo_milesimos,
                    (i.contado * 1000)::bigint AS contado_milesimos,
                    (i.diferenca * 1000)::bigint AS diferenca_milesimos
             FROM itens_do_inventario i JOIN insumos s ON s.id = i.insumo_id
             WHERE i.inventario_id = {id} ORDER BY lower(s.nome), i.id"
        )
        .select_as::<ItemDoInventario>()
        .await
    })
    .await?;
    let Some(inventario) = inventario else {
        laravel::abort!(404)
    };
    Ok(inertia::render(
        "Inventarios/Show",
        props! { inventario, itens, pode_editar },
    ))
}

/// Salva a contagem do inventário aberto. Campo vazio fica como não contado.
pub async fn update(Params(id): Params<i64>, Valid(dados): Valid<Contagem>) -> laravel::Result<Redirect> {
    let mut contagem = Vec::new();
    for item in dados.itens.unwrap_or_default() {
        let contado = match item.contado.as_deref().map(str::trim) {
            None | Some("") => None,
            Some(texto) => match milesimos(texto) {
                Ok(contado) => Some(contado),
                Err(erro) => invalid!(itens => erro),
            },
        };
        contagem.push((item.item_id, contado));
    }
    let loja = loja_ativa()?;
    let resultado = em_loja(loja, async |tx| {
        let aberto = db::query!(
            tx,
            "SELECT concluido_em IS NULL FROM inventarios WHERE id = {id} FOR UPDATE"
        )
        .scalar::<bool>()
        .await?;
        match aberto {
            None => return Ok(Err(None)),
            Some(false) => return Ok(Err(Some("Este inventário já foi concluído."))),
            Some(true) => {}
        }
        let do_inventario = db::query!(tx, "SELECT id FROM itens_do_inventario WHERE inventario_id = {id}")
            .select_as::<(i64,)>()
            .await?;
        if contagem
            .iter()
            .any(|(item, _)| !do_inventario.iter().any(|(outro,)| outro == item))
        {
            return Ok(Err(Some("Item não pertence a este inventário.")));
        }
        for (item, contado) in &contagem {
            let (item, contado) = (*item, *contado);
            db::query!(
                tx,
                "UPDATE itens_do_inventario SET contado = {contado}::numeric / 1000, updated_at = now()
                 WHERE id = {item} AND inventario_id = {id}"
            )
            .update()
            .await?;
        }
        Ok(Ok(()))
    })
    .await?;
    match resultado {
        Ok(()) => {}
        Err(None) => laravel::abort!(404),
        Err(Some(erro)) => invalid!(itens => erro),
    }
    inertia::flash("aviso", "Contagem salva.")?;
    Ok(redirect!(show, id))
}

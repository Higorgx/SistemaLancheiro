//! Compra recebida e entrada de mercadoria (H54, RF-12 CA2 a CA4). A compra liga os itens (insumo,
//! quantidade, custo unitário) a um fornecedor e é confirmada ao gravar: cada item soma ao saldo e
//! recalcula o custo médio ponderado, tudo numa transação. Proprietário e Gerente (D-48).

use laravel::auth::Authenticated;
use laravel::db::{self, AnyTransaction};
use laravel::http::Request;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use laravel::validation::{ValidatesRequest, invalid};
use serde::{Deserialize, Serialize};

use crate::acesso::{autorizar, exigir, loja_ativa, perfil_na_loja};
use crate::estoque::{ESCALA_DO_CUSTO, custo_medio, milesimos};
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[derive(Debug, Serialize, db::FromRow)]
pub struct Compra {
    pub id: i64,
    pub fornecedor: String,
    pub usuario: String,
    pub total_centavos: i64,
    pub recebida_em: Timestamp,
    #[db(json)]
    pub itens: Vec<ItemDaLista>,
    /// Conta a pagar da compra a prazo (H117): id e vencimento; nula se paga na hora.
    pub conta_id: Option<i64>,
    pub vencimento: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemDaLista {
    pub insumo: String,
    pub unidade: String,
    pub quantidade_milesimos: i64,
    pub custo_unitario_centavos: i64,
}

#[derive(Debug, Serialize, db::FromRow)]
pub struct Opcao {
    pub id: i64,
    pub nome: String,
}

#[derive(Debug, Serialize, db::FromRow)]
pub struct InsumoDaCompra {
    pub id: i64,
    pub nome: String,
    pub unidade: String,
    /// O que falta para chegar ao mínimo (H114 CA2) ou, se acaba em até 3 dias, para durar 7 (H144
    /// CA2), em milésimos; zero se não precisa comprar.
    pub falta_milesimos: i64,
    /// Custo médio atual, arredondado: a sugestão de custo da compra preenchida.
    pub custo_centavos: i64,
}

#[laravel::input]
pub struct NovaCompra {
    #[validate(required.message("Escolha o fornecedor."))]
    fornecedor_id: i64,
    #[validate(max_items(100).message("Use no máximo 100 itens."))]
    itens: Option<Vec<ItemDaCompra>>,
    /// A prazo (H117): vira conta a pagar do fornecedor com este vencimento. Sem data, paga na hora.
    #[validate(date.message("Informe uma data válida."))]
    vencimento: Option<Date>,
}

#[laravel::input]
pub struct ItemDaCompra {
    #[validate(required.message("Escolha o insumo."))]
    insumo_id: i64,
    #[validate(required.message("Informe a quantidade."))]
    quantidade: String,
    custo_unitario_centavos: Option<i64>,
}

impl ValidatesRequest for NovaCompra {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::EstoqueEditar).await
    }
}

/// As 50 compras mais novas, de um fornecedor ou de todos (Compras e a página do fornecedor, H118).
pub async fn recebidas(tx: &mut AnyTransaction<'_>, fornecedor: Option<i64>) -> laravel::Result<Vec<Compra>> {
    db::query!(
        tx,
        "SELECT c.id, f.nome AS fornecedor, u.name AS usuario, c.created_at AS recebida_em,
                (SELECT round(sum(i.quantidade * i.custo_unitario_centavos))::bigint
                 FROM itens_da_compra i WHERE i.compra_id = c.id) AS total_centavos,
                (SELECT json_agg(json_build_object(
                            'insumo', s.nome, 'unidade', s.unidade,
                            'quantidade_milesimos', (i.quantidade * 1000)::bigint,
                            'custo_unitario_centavos', i.custo_unitario_centavos) ORDER BY i.id)
                 FROM itens_da_compra i JOIN insumos s ON s.id = i.insumo_id
                 WHERE i.compra_id = c.id) AS itens,
                k.id AS conta_id, k.vencimento::text AS vencimento
         FROM compras c JOIN fornecedores f ON f.id = c.fornecedor_id JOIN users u ON u.id = c.usuario_id
         LEFT JOIN contas k ON k.compra_id = c.id
         WHERE {fornecedor}::bigint IS NULL OR c.fornecedor_id = {fornecedor}
         ORDER BY c.created_at DESC, c.id DESC LIMIT 50"
    )
    .select_as::<Compra>()
    .await
}

pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::EstoqueEditar).await?;
    let loja = loja_ativa()?;
    let (compras, fornecedores, insumos) = em_loja(loja, async |tx| {
        let compras = recebidas(tx, None).await?;
        let fornecedores = db::query!(tx, "SELECT id, nome FROM fornecedores ORDER BY lower(nome), id")
            .select_as::<Opcao>()
            .await?;
        let insumos = db::query!(
            tx,
            "SELECT id, nome, unidade,
                    round(greatest(minimo - saldo,
                                   CASE WHEN consumo > 0 AND saldo <= 3 * consumo THEN 7 * consumo - saldo END,
                                   0) * 1000)::int8 AS falta_milesimos,
                    round(custo_medio_centavos)::int8 AS custo_centavos
             FROM insumos, LATERAL (SELECT lancheiro_consumo_por_dia(id) AS consumo) c
             ORDER BY lower(nome), id"
        )
        .select_as::<InsumoDaCompra>()
        .await?;
        Ok((compras, fornecedores, insumos))
    })
    .await?;
    Ok(inertia::render(
        "Compras/Index",
        props! { compras, fornecedores, insumos },
    ))
}

/// Itens conferidos: (insumo, quantidade em milésimos, custo unitário em centavos). Quantidade ou
/// custo menor ou igual a zero impede confirmar (RF-12, erro; CA3 da H54).
fn conferir_itens(itens: Vec<ItemDaCompra>) -> Result<Vec<(i64, i64, i64)>, String> {
    if itens.is_empty() {
        return Err("Inclua pelo menos um item na compra.".into());
    }
    itens
        .into_iter()
        .map(|item| {
            let quantidade = match milesimos(&item.quantidade) {
                Ok(0) => return Err("A quantidade de cada item precisa ser maior que zero.".to_string()),
                Ok(quantidade) => quantidade,
                Err(erro) => return Err(erro),
            };
            match item.custo_unitario_centavos {
                None => Err("Informe o custo de cada item, como 12,50.".into()),
                Some(custo) if custo <= 0 => Err("O custo de cada item precisa ser maior que zero.".into()),
                Some(custo) => Ok((item.insumo_id, quantidade, custo)),
            }
        })
        .collect()
}

enum Recusa {
    Fornecedor,
    Insumo,
}

pub async fn store(usuario: Authenticated<User>, Valid(dados): Valid<NovaCompra>) -> laravel::Result<Redirect> {
    let itens = match conferir_itens(dados.itens.unwrap_or_default()) {
        Ok(itens) => itens,
        Err(erro) => invalid!(itens => erro),
    };
    let (loja, fornecedor, usuario) = (loja_ativa()?, dados.fornecedor_id, usuario.id as i64);
    let vencimento = dados.vencimento.map(|dia| dia.to_string());
    // A conta a pagar é do financeiro: a prazo só para quem lança contas.
    if vencimento.is_some()
        && !perfil_na_loja(loja, usuario)
            .await?
            .is_some_and(|perfil| perfil.permissoes().contains(&Permissao::FinanceiroLancar))
    {
        invalid!(vencimento => "Compra a prazo pede permissão para lançar contas. Peça a quem cuida do financeiro.");
    }
    let resultado = em_loja(loja, async |tx| {
        let existe = db::query!(tx, "SELECT EXISTS (SELECT 1 FROM fornecedores WHERE id = {fornecedor})")
            .scalar::<bool>()
            .await?;
        if existe != Some(true) {
            return Ok(Err(Recusa::Fornecedor));
        }
        for (insumo, _, _) in &itens {
            let existe = db::query!(tx, "SELECT EXISTS (SELECT 1 FROM insumos WHERE id = {insumo})")
                .scalar::<bool>()
                .await?;
            if existe != Some(true) {
                return Ok(Err(Recusa::Insumo));
            }
        }
        let compra = db::query!(
            tx,
            "INSERT INTO compras (tenant_id, fornecedor_id, usuario_id, created_at, updated_at)
             VALUES ({loja}, {fornecedor}, {usuario}, now(), now()) RETURNING id"
        )
        .scalar::<i64>()
        .await?;
        for (insumo, quantidade, custo) in &itens {
            let (insumo, quantidade, custo) = (*insumo, *quantidade, *custo);
            let (saldo, custo_atual) = db::query!(
                tx,
                "SELECT (saldo * 1000)::bigint, (custo_medio_centavos * {ESCALA_DO_CUSTO})::bigint
                 FROM insumos WHERE id = {insumo} FOR UPDATE"
            )
            .select_as::<(i64, i64)>()
            .await?
            .remove(0);
            let novo = custo_medio(saldo, custo_atual, quantidade, custo * ESCALA_DO_CUSTO);
            db::query!(
                tx,
                "INSERT INTO itens_da_compra (tenant_id, compra_id, insumo_id, quantidade, custo_unitario_centavos,
                                              saldo_anterior, custo_medio_anterior_centavos, created_at, updated_at)
                 VALUES ({loja}, {compra}, {insumo}, {quantidade}::numeric / 1000, {custo},
                         {saldo}::numeric / 1000, {custo_atual}::numeric / {ESCALA_DO_CUSTO}, now(), now())"
            )
            .insert()
            .await?;
            db::query!(
                tx,
                "UPDATE insumos SET saldo = saldo + {quantidade}::numeric / 1000,
                                    custo_medio_centavos = {novo}::numeric / {ESCALA_DO_CUSTO}, updated_at = now()
                 WHERE id = {insumo}"
            )
            .update()
            .await?;
        }
        if let Some(vencimento) = &vencimento {
            db::query!(
                tx,
                "INSERT INTO contas (tenant_id, tipo, origem, valor_centavos, vencimento, grupo, parcela, parcelas,
                                     usuario_id, compra_id, fornecedor_id, created_at, updated_at)
                 SELECT {loja}, 'pagar', left('Compra de ' || f.nome, 120),
                        (SELECT round(sum(quantidade * custo_unitario_centavos))::int8
                         FROM itens_da_compra WHERE compra_id = {compra}),
                        {vencimento}::date, gen_random_uuid(), 1, 1, {usuario}, {compra}, f.id, now(), now()
                 FROM fornecedores f WHERE f.id = {fornecedor}"
            )
            .insert()
            .await?;
        }
        Ok(Ok(()))
    })
    .await?;
    match resultado {
        Ok(()) => {}
        Err(Recusa::Fornecedor) => invalid!(fornecedor_id => "Escolha um fornecedor desta loja."),
        Err(Recusa::Insumo) => invalid!(itens => "Escolha insumos desta loja."),
    }
    inertia::flash(
        "aviso",
        if vencimento.is_some() {
            "Entrada confirmada e conta a pagar lançada."
        } else {
            "Entrada confirmada: saldo e custo médio atualizados."
        },
    )?;
    Ok(redirect!(index))
}

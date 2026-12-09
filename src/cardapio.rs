//! Cardápio digital público (H64 a H66, RF-15): o link traz o identificador público da loja; o
//! servidor resolve a loja, lê só o catálogo publicado e disponível e converte o pedido em venda
//! interna pelo mesmo caminho da venda do PDV (arquitetura, isolamento).

use laravel::db::{self, AnyTransaction};
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::Deserialize;
use serde_json::json;

use crate::catalogo::{self, Catalogo};
use crate::entrega::{Destino, Endereco};
use crate::sincronizacao::EventoDoAparelho;
use crate::tenant::{em_loja, na_plataforma};

pub struct LojaDoCardapio {
    pub id: i64,
    pub nome: String,
}

/// Loja com o cardápio publicado. Identificador inexistente ou cardápio fora do ar: nenhuma.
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

/// Catálogo atual, guardado como servido: o pedido feito com ele é conferido por ele (H33).
async fn servir(tx: &mut AnyTransaction<'_>, loja: i64) -> laravel::Result<Catalogo> {
    let versao = db::query!(tx, "SELECT versao FROM versoes_do_catalogo")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    let catalogo = catalogo::atual(tx, versao).await?;
    let dados = serde_json::to_string(&catalogo)?;
    db::query!(
        tx,
        "INSERT INTO catalogos_servidos (tenant_id, versao, dados, created_at, updated_at)
         VALUES ({loja}, {versao}, {dados}::jsonb, now(), now())
         ON CONFLICT (tenant_id, versao) DO NOTHING"
    )
    .insert()
    .await?;
    Ok(catalogo)
}

/// Catálogo da loja só com produtos disponíveis e as categorias que têm algum (H64 CA2).
pub async fn catalogo_publico(loja: i64) -> laravel::Result<Catalogo> {
    let mut catalogo = em_loja(loja, async |tx| servir(tx, loja).await).await?;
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

/// Pedido como o cliente montou no cardápio: os mesmos campos da venda do PDV.
#[derive(Debug, Clone, Deserialize)]
pub struct PedidoDoCliente {
    pub catalogo_versao: i64,
    pub total_centavos: i64,
    pub itens: Vec<serde_json::Value>,
    /// "entrega" ou "retirada" (H68 CA1).
    pub tipo_de_entrega: String,
    pub endereco: Option<Endereco>,
    pub destino: Destino,
    /// Taxa que o cliente viu antes de confirmar (H67 CA2): diferente da calculada agora, recusa.
    pub taxa_centavos: i64,
}

/// Converte o pedido em venda interna com canal "cardapio" (H66 CA1, CA2): mesma conferência,
/// comanda, ficha e aviso da cozinha da venda do balcão. Erro de conferência volta como motivo.
pub async fn confirmar(loja: i64, pedido: PedidoDoCliente) -> laravel::Result<Result<(Uuid, String), String>> {
    em_loja(loja, async |tx| {
        // ponytail: a venda exige usuário; o pedido sem login fica com o Proprietário mais antigo (D-60).
        let Some(responsavel) = db::query!(
            tx,
            "SELECT v.usuario_id FROM vinculos_loja_usuario v JOIN perfis p ON p.id = v.perfil_id
             WHERE p.chave = 'proprietario' AND v.ativo ORDER BY v.id LIMIT 1"
        )
        .scalar::<i64>()
        .await?
        else {
            return Ok(Err("Loja sem responsável para receber pedidos.".to_string()));
        };
        // Sem internet não há pedido público: catálogo mudado (preço, produto indisponível) volta ao
        // cliente para conferir, em vez de entrar marcado para revisão como a venda do PDV (H65 CA3).
        let atual = db::query!(tx, "SELECT versao FROM versoes_do_catalogo")
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        if atual != pedido.catalogo_versao {
            return Ok(Err("O cardápio mudou. Confira o pedido e confirme de novo.".to_string()));
        }
        let seguinte = db::query!(tx, "SELECT count(*) + 1 FROM vendas WHERE canal = 'cardapio'")
            .scalar::<i64>()
            .await?
            .unwrap_or(1);
        let numero = format!("C{seguinte}");
        let id = laravel::str::uuid7();
        let evento = EventoDoAparelho {
            id,
            loja,
            tipo: "venda_criada".to_string(),
            aparelho: "cardapio".to_string(),
            sequencia: 1,
            criado_em: Timestamp::now(),
            dados: json!({
                "numero": numero,
                "catalogo_versao": pedido.catalogo_versao,
                "total_centavos": pedido.total_centavos,
                "itens": pedido.itens,
            }),
        };
        let (tipo, taxa) = match pedido.tipo_de_entrega.as_str() {
            "retirada" => ("retirada", 0),
            "entrega" => {
                let Some(endereco) = &pedido.endereco else {
                    return Ok(Err("Informe o endereço da entrega.".to_string()));
                };
                let faltando = endereco.faltando();
                if !faltando.is_empty() {
                    return Ok(Err(format!("Endereço incompleto: falta {}.", faltando.join(", "))));
                }
                let destino = Destino {
                    bairro: Some(endereco.bairro.clone()),
                    ..pedido.destino.clone()
                };
                let taxa = match crate::entrega::taxa(tx, &destino).await? {
                    Ok(taxa) => taxa,
                    Err(motivo) => return Ok(Err(motivo)),
                };
                if taxa != pedido.taxa_centavos {
                    return Ok(Err(
                        "A taxa de entrega mudou. Confira o pedido e confirme de novo.".to_string()
                    ));
                }
                ("entrega", taxa)
            }
            _ => return Ok(Err("Escolha entrega ou retirada.".to_string())),
        };
        if let Err(motivo) = crate::vendas::criar(tx, &evento, responsavel).await? {
            return Ok(Err(motivo));
        }
        let endereco = match tipo {
            "entrega" => Some(serde_json::to_string(&pedido.endereco)?),
            _ => None,
        };
        db::query!(
            tx,
            "UPDATE vendas SET canal = 'cardapio', tipo_de_entrega = {tipo}, entrega = {endereco}::jsonb,
                    taxa_entrega_centavos = {taxa}, status_entrega = 'recebido',
                    estimativa_minutos = (SELECT tempo_estimado_minutos FROM configuracoes_loja)
             WHERE uuid = {id}"
        )
        .update()
        .await?;
        Ok(Ok((id, numero)))
    })
    .await
}

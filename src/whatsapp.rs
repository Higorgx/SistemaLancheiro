//! Modos de WhatsApp da loja (H74, RF-17): desligado, manual (o operador lança no PDV), link (o
//! cliente pede pelo cardápio digital) e integração (API oficial ou serviço por QR Code), que
//! entrega o pedido pelo webhook.

use laravel::db::{self, AnyTransaction};
use serde::Deserialize;
use serde_json::json;

use crate::tenant::em_loja;

/// Modo em uso. Com o módulo WhatsApp desligado, vale "desligado" seja qual for o modo salvo.
pub async fn modo(tx: &mut AnyTransaction<'_>) -> laravel::Result<String> {
    Ok(db::query!(
        tx,
        "SELECT CASE WHEN (modulos ->> 'whatsapp')::boolean THEN whatsapp_modo ELSE 'desligado' END
         FROM configuracoes_loja"
    )
    .scalar::<String>()
    .await?
    .unwrap_or_else(|| "desligado".to_string()))
}

/// Modo que recebe pedido pelo webhook.
pub fn integrado(modo: &str) -> bool {
    matches!(modo, "api" | "qrcode")
}

/// Pedido como a integração entrega: o id da mensagem torna a entrega repetida inofensiva.
#[derive(Debug, Deserialize)]
pub struct PedidoRecebido {
    pub id: String,
    pub telefone: String,
    pub itens: Vec<ItemRecebido>,
}

#[derive(Debug, Clone, Deserialize, serde::Serialize)]
pub struct ItemRecebido {
    pub produto_id: i64,
    pub quantidade: i32,
}

/// Resultado do pedido recebido: número da venda criada, ou o motivo de ficar pendente.
#[derive(Debug, PartialEq, Eq)]
pub enum Recebido {
    Criado(String),
    Pendente(String),
}

/// Converte o pedido da integração em venda com canal WhatsApp (H74 CA4), com o preço do catálogo
/// atual. O que não vira venda fica pendente com o motivo, para o operador lançar no PDV.
pub async fn receber(loja: i64, pedido: PedidoRecebido) -> laravel::Result<Recebido> {
    em_loja(loja, async |tx| {
        let mensagem = pedido.id.trim().to_string();
        let anterior = db::query!(
            tx,
            "SELECT estado, motivo, (SELECT numero FROM vendas WHERE id = venda_id)
             FROM pedidos_whatsapp WHERE mensagem_id = {mensagem}"
        )
        .select_as::<(String, Option<String>, Option<String>)>()
        .await?
        .into_iter()
        .next();
        if let Some((estado, motivo, numero)) = anterior {
            return Ok(match estado.as_str() {
                "criado" => Recebido::Criado(numero.unwrap_or_default()),
                _ => Recebido::Pendente(motivo.unwrap_or_default()),
            });
        }

        let resultado = criar_venda(tx, loja, &pedido.itens).await?;
        let (estado, motivo, venda) = match &resultado {
            Ok((venda, _)) => ("criado", None, Some(*venda)),
            Err(motivo) => ("pendente", Some(motivo.clone()), None),
        };
        let telefone: String = pedido.telefone.chars().filter(char::is_ascii_digit).take(20).collect();
        let itens = serde_json::to_value(&pedido.itens)?;
        db::query!(
            tx,
            "INSERT INTO pedidos_whatsapp (tenant_id, mensagem_id, telefone, itens, estado, motivo, venda_id,
                                           created_at, updated_at)
             VALUES ({loja}, {mensagem}, {telefone}, {itens}, {estado}, {motivo}, {venda}, now(), now())"
        )
        .insert()
        .await?;
        Ok(match resultado {
            Ok((_, numero)) => Recebido::Criado(numero),
            Err(motivo) => Recebido::Pendente(motivo),
        })
    })
    .await
}

async fn criar_venda(
    tx: &mut AnyTransaction<'_>,
    loja: i64,
    itens: &[ItemRecebido],
) -> laravel::Result<Result<(i64, String), String>> {
    if itens.is_empty() {
        return Ok(Err("Pedido sem itens.".to_string()));
    }
    let Some(responsavel) = crate::cardapio::responsavel(tx).await? else {
        return Ok(Err("Loja sem responsável para receber pedidos.".to_string()));
    };
    let catalogo = crate::catalogo::servir(tx, loja).await?;
    let mut total = 0;
    let mut vendidos = Vec::new();
    for item in itens {
        // Produto fora do catálogo vai com preço zero: a conferência da venda recusa com o motivo.
        let preco = catalogo
            .produtos
            .iter()
            .find(|produto| produto.id == item.produto_id)
            .map_or(0, |produto| produto.preco_centavos);
        total += preco * i64::from(item.quantidade);
        vendidos.push(json!({
            "produto_id": item.produto_id,
            "quantidade": item.quantidade,
            "preco_centavos": preco,
            "opcoes": [],
        }));
    }
    let dados = json!({ "catalogo_versao": catalogo.versao, "total_centavos": total, "itens": vendidos });
    let (uuid, numero) = match crate::vendas::criar_no_servidor(tx, loja, responsavel, "whatsapp", "W", dados).await? {
        Ok(criada) => criada,
        Err(motivo) => return Ok(Err(motivo)),
    };
    let id = db::query!(tx, "SELECT id FROM vendas WHERE uuid = {uuid}")
        .scalar::<i64>()
        .await?
        .ok_or_else(|| laravel::Error::msg("venda do WhatsApp sem id"))?;
    Ok(Ok((id, numero)))
}

/// Dias que o texto das mensagens recebidas fica guardado (H96 CA5): o bastante para atender o
/// pedido e conferir depois; mais que isso é dado pessoal sem uso.
pub const RETENCAO_DE_MENSAGENS_DIAS: i64 = 30;

/// Mensagem que o cliente mandou, repassada pelo serviço por QR Code.
#[derive(Debug, Deserialize)]
pub struct MensagemRecebida {
    pub id: String,
    pub telefone: String,
    pub texto: String,
}

/// Guarda a mensagem ligada ao cliente com o mesmo telefone (H96 CA3). Repetida pelo id, ignora.
pub async fn registrar_mensagem(loja: i64, mensagem: MensagemRecebida) -> laravel::Result<()> {
    let id = mensagem.id.trim().chars().take(120).collect::<String>();
    let telefone: String = mensagem
        .telefone
        .chars()
        .filter(char::is_ascii_digit)
        .take(20)
        .collect();
    let texto: String = mensagem.texto.chars().take(4096).collect();
    em_loja(loja, async |tx| {
        // O WhatsApp manda com o código do país (55...); o cadastro costuma ter só DDD e número.
        db::query!(
            tx,
            "INSERT INTO mensagens_whatsapp (tenant_id, mensagem_id, telefone, texto, cliente_id, recebida_em)
             VALUES ({loja}, {id}, {telefone}, {texto},
                     (SELECT c.id FROM clientes c
                      WHERE c.anonimizado_em IS NULL AND length(c.telefone) >= 10
                        AND {telefone} LIKE '%' || c.telefone
                      ORDER BY c.id LIMIT 1),
                     now())
             ON CONFLICT (tenant_id, mensagem_id) DO NOTHING"
        )
        .statement()
        .await
    })
    .await?;
    Ok(())
}

/// Apaga das lojas as mensagens além do prazo de retenção. Devolve quantas saíram.
pub async fn apagar_mensagens_vencidas() -> laravel::Result<u64> {
    let lojas =
        crate::tenant::na_plataforma(async |tx| db::query!(tx, "SELECT id FROM lojas").select_as::<(i64,)>().await)
            .await?;
    let mut apagadas = 0;
    for (loja,) in lojas {
        apagadas += em_loja(loja, async |tx| {
            db::query!(
                tx,
                "DELETE FROM mensagens_whatsapp
                 WHERE recebida_em < now() - make_interval(days => {RETENCAO_DE_MENSAGENS_DIAS}::int)"
            )
            .delete()
            .await
        })
        .await?;
    }
    Ok(apagadas)
}

/// Estados que o serviço por QR Code informa.
pub const ESTADOS: [&str; 5] = ["desconectado", "conectando", "qrcode", "conectado", "reconectando"];

/// Guarda o estado avisado pelo serviço. Estado desconhecido é ignorado.
pub async fn mudar_estado(loja: i64, estado: &str) -> laravel::Result<()> {
    if !ESTADOS.contains(&estado) {
        return Ok(());
    }
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE configuracoes_loja SET whatsapp_estado = {estado}, updated_at = now()"
        )
        .update()
        .await
    })
    .await?;
    Ok(())
}

/// Estado da conexão por QR Code para o trilho; nulo fora desse modo.
pub async fn estado_no_trilho(loja: i64) -> laravel::Result<Option<String>> {
    em_loja(loja, async |tx| {
        if modo(tx).await? != "qrcode" {
            return Ok(None);
        }
        db::query!(tx, "SELECT whatsapp_estado FROM configuracoes_loja")
            .scalar::<String>()
            .await
    })
    .await
}

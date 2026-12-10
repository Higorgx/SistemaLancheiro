//! Modos de WhatsApp da loja (H74, RF-17): desligado, manual (o operador lança no PDV), link (o
//! cliente pede pelo cardápio digital) e integração (API oficial ou serviço por QR Code), que
//! entrega o pedido pelo webhook.

use laravel::db::{self, AnyTransaction};
use serde::Deserialize;
use serde_json::json;

use crate::tenant::em_loja;

/// Modo em uso. Com o módulo WhatsApp desligado pelo dono ou bloqueado pela plataforma (plano,
/// exceção, interruptor geral, assinatura suspensa), vale "desligado" seja qual for o modo salvo.
pub async fn modo(tx: &mut AnyTransaction<'_>) -> laravel::Result<String> {
    if crate::plataforma::funcionalidades::regras_na_transacao(tx)
        .await?
        .bloqueio("whatsapp")
        .is_some()
    {
        return Ok("desligado".to_string());
    }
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
    crate::cardapio::garantir_cardapio_online(loja).await?;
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
        if let Ok((venda, _)) = &resultado {
            avisar_status(tx, *venda, "confirmado").await?;
        }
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
    /// Nome do perfil de quem escreveu, quando o WhatsApp manda.
    #[serde(default)]
    pub nome: Option<String>,
}

/// Guarda a mensagem ligada ao cliente com o mesmo telefone (H96 CA3). Repetida pelo id, ignora.
/// Mensagem nova pode ganhar a resposta automática com o link do cardápio (H98 CA1).
pub async fn registrar_mensagem(loja: i64, link_do_cardapio: &str, mensagem: MensagemRecebida) -> laravel::Result<()> {
    let id = mensagem.id.trim().chars().take(120).collect::<String>();
    let telefone: String = mensagem
        .telefone
        .chars()
        .filter(char::is_ascii_digit)
        .take(20)
        .collect();
    let texto: String = mensagem.texto.chars().take(4096).collect();
    let nome = mensagem
        .nome
        .map(|nome| nome.trim().chars().take(100).collect::<String>())
        .filter(|nome| !nome.is_empty());
    em_loja(loja, async |tx| {
        // O WhatsApp manda com o código do país (55...); o cadastro costuma ter só DDD e número.
        let inserida = db::query!(
            tx,
            "INSERT INTO mensagens_whatsapp (tenant_id, mensagem_id, telefone, texto, nome_do_perfil, cliente_id, recebida_em)
             VALUES ({loja}, {id}, {telefone}, {texto}, {nome},
                     (SELECT c.id FROM clientes c
                      WHERE c.anonimizado_em IS NULL
                        AND EXISTS (SELECT 1 FROM unnest(c.telefone || c.telefones_extras) t
                                    WHERE length(t) >= 10 AND {telefone} LIKE '%' || t)
                      ORDER BY c.id LIMIT 1),
                     now())
             ON CONFLICT (tenant_id, mensagem_id) DO NOTHING"
        )
        .update()
        .await?;
        if inserida == 0 {
            return Ok(());
        }
        let resposta = db::query!(
            tx,
            "SELECT coalesce(whatsapp_resposta_texto, 'Olá! Faça seu pedido pelo nosso cardápio:')
             FROM configuracoes_loja c
             WHERE c.whatsapp_resposta_automatica
               AND NOT EXISTS (SELECT 1 FROM fila_whatsapp f
                               WHERE f.motivo = 'resposta' AND f.telefone = {telefone}
                                 AND f.created_at > now() - make_interval(hours => {RESPOSTA_POR_NUMERO_HORAS}::int))"
        )
        .scalar::<String>()
        .await?;
        if let Some(resposta) = resposta {
            // Fechada ou pausada, não convida a pedir: diz quando abre e manda o cardápio para ver.
            let texto = match crate::funcionamento::resposta_fechada(tx, link_do_cardapio).await? {
                Some(fechada) => fechada,
                None => format!("{resposta} {link_do_cardapio}"),
            };
            enfileirar(tx, &telefone, &texto, "resposta", None).await?;
        }
        Ok(())
    })
    .await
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

/// Uma resposta automática por número neste intervalo, por mais que ele escreva.
pub const RESPOSTA_POR_NUMERO_HORAS: i64 = 12;
/// Envios automáticos por loja a cada minuto; entre um e outro, de 4 a 9 segundos, sorteado.
pub const LIMITE_POR_MINUTO: i64 = 6;
/// Minutos que a mensagem espera na fila; depois disso não faz mais sentido e não sai.
pub const VALIDADE_DA_RESPOSTA_MINUTOS: i64 = 30;
pub const VALIDADE_DO_STATUS_MINUTOS: i64 = 120;

/// Número no formato do WhatsApp: só dígitos, com o 55 quando veio só DDD e número.
pub fn numero_whatsapp(telefone: &str) -> String {
    let digitos: String = telefone.chars().filter(char::is_ascii_digit).collect();
    if matches!(digitos.len(), 10 | 11) {
        format!("55{digitos}")
    } else {
        digitos
    }
}

/// O único caminho de envio (H98 CA3): só para quem escreveu à loja nas últimas 24 horas (mensagem
/// ou pedido que chegou pelo WhatsApp). Com `venda`, também precisa ser o telefone daquele pedido
/// ainda em andamento. No status de um pedido também vale quem já tem histórico com a loja (H149):
/// alguma mensagem guardada (30 dias) ou cliente cadastrado com outra compra. O telefone digitado
/// num pedido do cardápio, sozinho, não basta: qualquer um poderia fazer a loja mandar mensagem
/// para um número de outra pessoa. Devolve se entrou na fila.
pub async fn enfileirar(
    tx: &mut AnyTransaction<'_>,
    telefone: &str,
    texto: &str,
    motivo: &str,
    venda: Option<i64>,
) -> laravel::Result<bool> {
    if !integrado(&modo(tx).await?) {
        return Ok(false);
    }
    let telefone = numero_whatsapp(telefone);
    let escreveu = db::query!(
        tx,
        "SELECT EXISTS (SELECT 1 FROM mensagens_whatsapp
                        WHERE telefone = {telefone} AND recebida_em > now() - interval '1 day')
             OR EXISTS (SELECT 1 FROM pedidos_whatsapp
                        WHERE created_at > now() - interval '1 day'
                          AND length(regexp_replace(telefone, '[^0-9]', '', 'g')) >= 10
                          AND {telefone} LIKE '%' || regexp_replace(telefone, '[^0-9]', '', 'g'))
             OR ({venda}::int8 IS NOT NULL AND (
                    EXISTS (SELECT 1 FROM mensagens_whatsapp WHERE telefone = {telefone})
                 OR EXISTS (SELECT 1 FROM clientes c JOIN vendas v ON v.cliente_id = c.id
                            CROSS JOIN unnest(c.telefone || c.telefones_extras) t
                            WHERE v.id <> {venda} AND c.anonimizado_em IS NULL
                              AND length(t) >= 10 AND {telefone} LIKE '%' || t)))"
    )
    .scalar::<bool>()
    .await?
    .unwrap_or(false);
    let do_pedido = match venda {
        None => true,
        Some(venda) => {
            db::query!(
                tx,
                "SELECT count(*) FROM vendas v
             LEFT JOIN clientes c ON c.id = v.cliente_id
             LEFT JOIN pedidos_whatsapp p ON p.venda_id = v.id
             WHERE v.id = {venda} AND coalesce(v.status_entrega, '') NOT IN ('entregue', 'retirado')
               AND EXISTS (SELECT 1 FROM unnest(ARRAY[v.entrega ->> 'telefone', v.celular_do_cliente, c.telefone,
                                                    p.telefone]) t
                           WHERE length(regexp_replace(t, '[^0-9]', '', 'g')) >= 10
                             AND {telefone} LIKE '%' || regexp_replace(t, '[^0-9]', '', 'g'))"
            )
            .scalar::<i64>()
            .await?
            .unwrap_or_default()
                > 0
        }
    };
    let liberado = escreveu && do_pedido;
    if !liberado {
        return Ok(false);
    }
    let validade = match motivo {
        "resposta" => VALIDADE_DA_RESPOSTA_MINUTOS,
        _ => VALIDADE_DO_STATUS_MINUTOS,
    };
    let texto: String = texto.chars().take(1000).collect();
    db::query!(
        tx,
        "INSERT INTO fila_whatsapp (tenant_id, telefone, texto, motivo, venda_id, valida_ate)
         VALUES (current_setting('app.current_tenant_id')::bigint, {telefone}, {texto}, {motivo}, {venda},
                 now() + make_interval(mins => {validade}::int))"
    )
    .insert()
    .await?;
    Ok(true)
}

/// Aviso de status ao cliente do próprio pedido (H98 CA2): "confirmado", "saiu" ou "pronto".
pub async fn avisar_status(tx: &mut AnyTransaction<'_>, venda: i64, evento: &str) -> laravel::Result<()> {
    let Some((numero, estimativa, telefone)) = db::query!(
        tx,
        "SELECT v.numero, v.estimativa_minutos,
                coalesce(v.entrega ->> 'telefone', v.celular_do_cliente, c.telefone, p.telefone)
         FROM vendas v
         LEFT JOIN clientes c ON c.id = v.cliente_id
         LEFT JOIN pedidos_whatsapp p ON p.venda_id = v.id
         WHERE v.id = {venda}"
    )
    .select_as::<(String, Option<i32>, Option<String>)>()
    .await?
    .into_iter()
    .next() else {
        return Ok(());
    };
    let Some(telefone) = telefone else {
        return Ok(());
    };
    let texto = match evento {
        "confirmado" => match estimativa {
            Some(minutos) => format!("Pedido {numero} confirmado. Previsão: {minutos} minutos."),
            None => format!("Pedido {numero} confirmado."),
        },
        "saiu" => format!("Pedido {numero} saiu para entrega."),
        "pronto" => format!("Pedido {numero} pronto para retirada."),
        _ => return Ok(()),
    };
    enfileirar(tx, &telefone, &texto, "status", Some(venda)).await?;
    Ok(())
}

/// Envia a próxima mensagem da fila da loja, se o intervalo e o limite deixarem (H98 CA4, CA5).
/// Serviço fora do ar deixa a mensagem na fila; vencida não sai. Devolve o que aconteceu.
pub async fn enviar_da_fila(loja: i64) -> laravel::Result<Option<&'static str>> {
    use crate::adapters::whatsapp::{ProvedorWhatsApp, provedor_configurado};
    use crate::servico_whatsapp::WhatsAppPorQrCode;

    em_loja(loja, async |tx| {
        let modo = modo(tx).await?;
        if !integrado(&modo) {
            return Ok(None);
        }
        db::query!(
            tx,
            "UPDATE fila_whatsapp SET estado = 'vencida', updated_at = now()
             WHERE estado = 'pendente' AND valida_ate < now()"
        )
        .update()
        .await?;
        let pode = db::query!(
            tx,
            "SELECT coalesce(whatsapp_proximo_envio_em <= now(), true)
                    AND (SELECT count(*) FROM fila_whatsapp
                         WHERE enviada_em > now() - interval '1 minute') < {LIMITE_POR_MINUTO}
             FROM configuracoes_loja FOR UPDATE"
        )
        .scalar::<bool>()
        .await?
        .unwrap_or(false);
        if !pode {
            return Ok(None);
        }
        let Some((id, telefone, texto)) = db::query!(
            tx,
            "SELECT id, telefone, texto FROM fila_whatsapp WHERE estado = 'pendente'
             ORDER BY id LIMIT 1 FOR UPDATE SKIP LOCKED"
        )
        .select_as::<(i64, String, String)>()
        .await?
        .into_iter()
        .next() else {
            return Ok(None);
        };
        let enviado = if modo == "qrcode" {
            WhatsAppPorQrCode::da_loja(loja).enviar(&telefone, &texto).await
        } else {
            provedor_configurado(laravel::config().section::<crate::config::services::Provedores>())?
                .enviar(&telefone, &texto)
                .await
        };
        db::query!(
            tx,
            "UPDATE configuracoes_loja
             SET whatsapp_proximo_envio_em = now() + make_interval(secs => 4 + random() * 5)"
        )
        .update()
        .await?;
        if let Err(erro) = enviado {
            tracing::warn!("WhatsApp da loja {loja} não enviou: {erro}");
            db::query!(
                tx,
                "UPDATE fila_whatsapp SET tentativas = tentativas + 1, updated_at = now() WHERE id = {id}"
            )
            .update()
            .await?;
            return Ok(Some("falhou"));
        }
        db::query!(
            tx,
            "UPDATE fila_whatsapp SET estado = 'enviada', enviada_em = now(), updated_at = now() WHERE id = {id}"
        )
        .update()
        .await?;
        Ok(Some("enviada"))
    })
    .await
}

/// Tarefa agendada: uma passada pela fila de cada loja. Erro numa loja não para as outras.
// ponytail: passa por todas as lojas a cada tique; filtrar só as com fila quando houver muitas.
pub async fn enviar_filas() -> laravel::Result<()> {
    let lojas =
        crate::tenant::na_plataforma(async |tx| db::query!(tx, "SELECT id FROM lojas").select_as::<(i64,)>().await)
            .await?;
    for (loja,) in lojas {
        if let Err(erro) = enviar_da_fila(loja).await {
            tracing::warn!("fila de WhatsApp da loja {loja}: {erro}");
        }
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::numero_whatsapp;

    #[test]
    fn numero_ganha_o_55_quando_vem_so_com_ddd() {
        assert_eq!(numero_whatsapp("(51) 98765-4321"), "5551987654321");
        assert_eq!(numero_whatsapp("5551987654321"), "5551987654321");
        assert_eq!(numero_whatsapp("51 3333-4444"), "555133334444");
    }
}

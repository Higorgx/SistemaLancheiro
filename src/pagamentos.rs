//! Recebimento da venda (H38, RF-10 CA1 a CA4, RF-09 erro de caixa fechado; Pix pela chave na H102). O pagamento chega pela
//! fila do aparelho como `pagamento_registrado`, com uma ou mais partes (pagamento misto). Só o
//! dinheiro pode passar do que falta, e a diferença vira troco.

use laravel::db::{self, AnyTransaction};
use serde::Deserialize;

use crate::caixa::caixa_do_aparelho;
use crate::sincronizacao::EventoDoAparelho;
use crate::vendas::reais;

#[derive(Debug, Clone, Deserialize, serde::Serialize, PartialEq)]
pub struct Parte {
    pub forma: String,
    /// Quanto da venda esta parte paga.
    pub valor_centavos: i64,
    /// Dinheiro entregue pelo cliente; o que passa do valor é troco. Vazio: o valor exato.
    pub recebido_centavos: Option<i64>,
    /// Cartão: "credito" ou "debito", digitado no PDV sem integração TEF.
    pub cartao_tipo: Option<String>,
    pub bandeira: Option<String>,
    /// Pix pela chave: o operador conferiu no banco e confirmou (H102). Sem confirmação, a parte
    /// fica registrada e a venda continua pendente.
    pub confirmado: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct Pagamento {
    pub venda: laravel::str::Uuid,
    pub partes: Vec<Parte>,
}

#[derive(Debug, PartialEq)]
pub struct Conferido {
    pub troco_centavos: i64,
    pub quitada: bool,
}

/// Regras do pagamento sobre o que a venda ainda deve. Pagar menos que o total deixa a venda
/// pendente; pagar mais só vale em dinheiro e vira troco.
pub fn conferir(total: i64, ja_pago: i64, partes: &[Parte]) -> Result<Conferido, String> {
    if partes.is_empty() || partes.len() > 10 {
        return Err("O pagamento precisa de 1 a 10 partes.".to_string());
    }
    let mut troco = 0;
    for parte in partes {
        if parte.valor_centavos <= 0 {
            return Err("Cada parte do pagamento precisa de valor maior que zero.".to_string());
        }
        match parte.forma.as_str() {
            "dinheiro" => {
                let recebido = parte.recebido_centavos.unwrap_or(parte.valor_centavos);
                if recebido < parte.valor_centavos {
                    return Err("O dinheiro recebido é menor que o valor da parte.".to_string());
                }
                troco += recebido - parte.valor_centavos;
            }
            "pix_chave" => {}
            "cartao" => {
                if !matches!(parte.cartao_tipo.as_deref(), Some("credito" | "debito")) {
                    return Err("Informe se o cartão é de crédito ou de débito.".to_string());
                }
                let bandeira = parte.bandeira.as_deref().unwrap_or("").trim();
                if bandeira.is_empty() || bandeira.chars().count() > 30 {
                    return Err("Informe a bandeira do cartão.".to_string());
                }
            }
            forma => return Err(format!("Forma de pagamento desconhecida: {forma}.")),
        }
    }
    let pago = ja_pago + partes.iter().map(|parte| parte.valor_centavos).sum::<i64>();
    if pago > total {
        return Err(format!(
            "O pagamento passa do total da venda: faltam {}.",
            reais(total - ja_pago)
        ));
    }
    Ok(Conferido {
        troco_centavos: troco,
        quitada: pago == total,
    })
}

/// Grava as partes no caixa aberto do aparelho e marca a venda como paga quando quita.
/// `Ok(Err(motivo))` rejeita sem gravar nada.
pub async fn registrar(
    tx: &mut AnyTransaction<'_>,
    evento: &EventoDoAparelho,
    usuario_id: i64,
    qualquer_caixa: bool,
) -> laravel::Result<Result<(), String>> {
    let pagamento: Pagamento = match serde_json::from_value(evento.dados.clone()) {
        Ok(pagamento) => pagamento,
        Err(erro) => return Ok(Err(format!("Dados do pagamento inválidos: {erro}"))),
    };

    let fechado = "Caixa fechado: abra o caixa deste aparelho para receber.";
    let caixa = match caixa_do_aparelho(tx, &evento.aparelho, usuario_id, qualquer_caixa, fechado).await? {
        Ok(caixa) => caixa,
        Err(motivo) => return Ok(Err(motivo)),
    };

    let uuid = pagamento.venda;
    let venda = db::query!(
        tx,
        "SELECT id, numero, total_centavos + taxa_entrega_centavos + taxa_servico_centavos AS total_centavos, situacao FROM vendas
         WHERE uuid = {uuid} FOR UPDATE"
    )
    .select()
    .await?;
    let Some(venda) = venda.first() else {
        return Ok(Err(
            "A venda deste pagamento não foi confirmada no servidor.".to_string()
        ));
    };
    let (venda_id, numero, total, situacao): (i64, String, i64, String) = (
        venda.try_get("id")?,
        venda.try_get("numero")?,
        venda.try_get("total_centavos")?,
        venda.try_get("situacao")?,
    );
    if situacao == "paga" {
        return Ok(Err(format!("A venda {numero} já está paga.")));
    }
    if situacao != "pendente" {
        return Ok(Err(format!("A venda {numero} foi {situacao} e não recebe pagamento.")));
    }
    let ja_pago = db::query!(
        tx,
        "SELECT coalesce(sum(valor_centavos), 0)::bigint FROM pagamentos
         WHERE venda_id = {venda_id} AND revertido_em IS NULL"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);
    if let Err(motivo) = conferir(total, ja_pago, &pagamento.partes) {
        return Ok(Err(motivo));
    }

    let (loja, evento_id, feito_em) = (evento.loja, evento.id, evento.criado_em);
    for (posicao, parte) in pagamento.partes.iter().enumerate() {
        let numero_da_parte = posicao as i16 + 1;
        let (forma, valor) = (&parte.forma, parte.valor_centavos);
        let dinheiro = forma == "dinheiro";
        let recebido = dinheiro.then(|| parte.recebido_centavos.unwrap_or(valor));
        let troco = recebido.map_or(0, |recebido| recebido - valor);
        let cartao = forma == "cartao";
        let bandeira = cartao
            .then(|| parte.bandeira.as_deref().map(|bandeira| bandeira.trim().to_string()))
            .flatten();
        let cartao_tipo = cartao.then(|| parte.cartao_tipo.clone()).flatten();
        let pix_confirmado = forma == "pix_chave" && parte.confirmado == Some(true);
        let (confirmado_em, confirmado_por) = if pix_confirmado {
            (Some(feito_em), Some(usuario_id))
        } else {
            (None, None)
        };
        db::query!(
            tx,
            "INSERT INTO pagamentos
                 (tenant_id, venda_id, caixa_id, evento_id, parte, forma, valor_centavos, recebido_centavos,
                  troco_centavos, cartao_tipo, bandeira, usuario_id, feito_no_aparelho_em,
                  pix_confirmado_em, pix_confirmado_por, created_at, updated_at)
             VALUES ({loja}, {venda_id}, {caixa}, {evento_id}, {numero_da_parte}, {forma}, {valor}, {recebido},
                     {troco}, {cartao_tipo}, {bandeira}, {usuario_id}, {feito_em},
                     {confirmado_em}, {confirmado_por}, now(), now())"
        )
        .insert()
        .await?;
        if pix_confirmado {
            auditar_pix(tx, loja, usuario_id, &numero, valor).await?;
        }
    }
    quitar_se_pago(tx, venda_id, total).await?;
    let documento = comprovante(&numero, &pagamento.partes);
    crate::impressao::gerar_se_ativo(tx, loja, "pagamento", &documento, usuario_id).await?;
    Ok(Ok(()))
}

/// Comprovante de pagamento do caixa (H42): número da venda, cada parte e o troco.
pub fn comprovante(numero: &str, partes: &[Parte]) -> String {
    let mut linhas = vec![format!("PAGAMENTO - Pedido {numero}")];
    let mut troco = 0;
    for parte in partes {
        let forma = match parte.forma.as_str() {
            "dinheiro" => "Dinheiro".to_string(),
            "pix_chave" => "Pix".to_string(),
            _ => format!(
                "Cartão {} {}",
                if parte.cartao_tipo.as_deref() == Some("credito") {
                    "crédito"
                } else {
                    "débito"
                },
                parte.bandeira.as_deref().unwrap_or("").trim()
            ),
        };
        linhas.push(format!("{forma}: {}", reais(parte.valor_centavos)));
        troco += parte
            .recebido_centavos
            .map_or(0, |recebido| recebido - parte.valor_centavos);
    }
    if troco > 0 {
        linhas.push(format!("Troco: {}", reais(troco)));
    }
    linhas.join("\n")
}

/// Confirmação do Pix pela chave vai para a auditoria com quem e quando (RF-10 CA8).
async fn auditar_pix(
    tx: &mut AnyTransaction<'_>,
    loja: i64,
    usuario_id: i64,
    numero: &str,
    valor: i64,
) -> laravel::Result<()> {
    let motivo = format!("Pix pela chave confirmado na venda {numero}: {}", reais(valor));
    db::query!(
        tx,
        "INSERT INTO auditorias (tenant_id, acao, usuario_id, autorizador_id, motivo, created_at, updated_at)
         VALUES ({loja}, 'pix_confirmado', {usuario_id}, {usuario_id}, {motivo}, now(), now())"
    )
    .insert()
    .await?;
    Ok(())
}

/// A venda passa a paga quando o que entrou de fato cobre o total: Pix pela chave só conta confirmado
/// (RF-10, erro "Pix pela chave não confirmado não fecha a venda como paga").
async fn quitar_se_pago(tx: &mut AnyTransaction<'_>, venda_id: i64, total: i64) -> laravel::Result<()> {
    db::query!(
        tx,
        "UPDATE vendas SET situacao = 'paga', updated_at = now()
         WHERE id = {venda_id} AND {total} = (
             SELECT coalesce(sum(valor_centavos), 0) FROM pagamentos
             WHERE venda_id = {venda_id} AND revertido_em IS NULL
                 AND (forma <> 'pix_chave' OR pix_confirmado_em IS NOT NULL))"
    )
    .update()
    .await?;
    Ok(())
}

#[derive(Debug, Deserialize)]
struct PixConfirmado {
    venda: laravel::str::Uuid,
}

/// Evento `pix_confirmado` (H102 CA2): confirma o Pix pela chave ainda não confirmado da venda, no
/// caixa aberto do aparelho. Pela fila, sem duplicar: o evento repetido é ignorado pelo UUID, e um
/// segundo evento para o mesmo Pix é recusado.
pub async fn confirmar_pix(
    tx: &mut AnyTransaction<'_>,
    evento: &EventoDoAparelho,
    usuario_id: i64,
    qualquer_caixa: bool,
) -> laravel::Result<Result<(), String>> {
    let pedido: PixConfirmado = match serde_json::from_value(evento.dados.clone()) {
        Ok(pedido) => pedido,
        Err(erro) => return Ok(Err(format!("Dados da confirmação inválidos: {erro}"))),
    };
    let fechado = "Caixa fechado: abra o caixa deste aparelho para confirmar o Pix.";
    let caixa = match caixa_do_aparelho(tx, &evento.aparelho, usuario_id, qualquer_caixa, fechado).await? {
        Ok(caixa) => caixa,
        Err(motivo) => return Ok(Err(motivo)),
    };
    let uuid = pedido.venda;
    let venda = db::query!(
        tx,
        "SELECT id, numero, total_centavos + taxa_entrega_centavos + taxa_servico_centavos AS total_centavos FROM vendas
         WHERE uuid = {uuid} FOR UPDATE"
    )
    .select()
    .await?;
    let Some(venda) = venda.first() else {
        return Ok(Err("A venda deste Pix não foi confirmada no servidor.".to_string()));
    };
    let (venda_id, numero, total): (i64, String, i64) = (
        venda.try_get("id")?,
        venda.try_get("numero")?,
        venda.try_get("total_centavos")?,
    );
    let feito_em = evento.criado_em;
    let valor = db::query!(
        tx,
        "WITH confirmados AS (
             UPDATE pagamentos SET pix_confirmado_em = {feito_em}, pix_confirmado_por = {usuario_id},
                 updated_at = now()
             WHERE venda_id = {venda_id} AND caixa_id = {caixa} AND forma = 'pix_chave'
                 AND pix_confirmado_em IS NULL
             RETURNING valor_centavos)
         SELECT sum(valor_centavos)::bigint FROM confirmados"
    )
    .scalar::<Option<i64>>()
    .await?
    .flatten();
    let Some(valor) = valor else {
        return Ok(Err(format!("Não há Pix a confirmar na venda {numero} neste caixa.")));
    };
    auditar_pix(tx, evento.loja, usuario_id, &numero, valor).await?;
    quitar_se_pago(tx, venda_id, total).await?;
    Ok(Ok(()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dinheiro(valor: i64, recebido: Option<i64>) -> Parte {
        Parte {
            forma: "dinheiro".to_string(),
            valor_centavos: valor,
            recebido_centavos: recebido,
            cartao_tipo: None,
            bandeira: None,
            confirmado: None,
        }
    }

    fn cartao(valor: i64, tipo: &str, bandeira: &str) -> Parte {
        Parte {
            forma: "cartao".to_string(),
            valor_centavos: valor,
            recebido_centavos: None,
            cartao_tipo: Some(tipo.to_string()),
            bandeira: Some(bandeira.to_string()),
            confirmado: None,
        }
    }

    #[test]
    fn misto_que_soma_o_total_quita() {
        let partes = [dinheiro(2000, None), cartao(2300, "debito", "Visa")];
        assert_eq!(
            conferir(4300, 0, &partes),
            Ok(Conferido {
                troco_centavos: 0,
                quitada: true
            })
        );
    }

    #[test]
    fn menos_que_o_total_deixa_pendente_e_mais_nao_fecha() {
        assert_eq!(conferir(4300, 0, &[dinheiro(2000, None)]).map(|c| c.quitada), Ok(false));
        assert_eq!(
            conferir(4300, 2000, &[cartao(2300, "credito", "Elo")]).map(|c| c.quitada),
            Ok(true)
        );
        let passou = conferir(4300, 0, &[dinheiro(2000, None), cartao(3000, "credito", "Elo")]);
        assert_eq!(
            passou,
            Err("O pagamento passa do total da venda: faltam R$ 43,00.".to_string())
        );
        assert!(conferir(4300, 4300, &[dinheiro(1, None)]).is_err());
    }

    #[test]
    fn dinheiro_acima_da_parte_vira_troco() {
        assert_eq!(
            conferir(4300, 0, &[dinheiro(4300, Some(5000))]),
            Ok(Conferido {
                troco_centavos: 700,
                quitada: true
            })
        );
        assert!(conferir(4300, 0, &[dinheiro(4300, Some(4000))]).is_err());
    }

    #[test]
    fn cartao_exige_tipo_e_bandeira() {
        assert!(conferir(1000, 0, &[cartao(1000, "debito", "Mastercard")]).is_ok());
        assert_eq!(
            conferir(1000, 0, &[cartao(1000, "voucher", "Visa")]),
            Err("Informe se o cartão é de crédito ou de débito.".to_string())
        );
        assert_eq!(
            conferir(1000, 0, &[cartao(1000, "credito", "  ")]),
            Err("Informe a bandeira do cartão.".to_string())
        );
    }

    #[test]
    fn parte_sem_valor_ou_forma_desconhecida_nao_vale() {
        assert!(conferir(1000, 0, &[]).is_err());
        assert!(conferir(1000, 0, &[dinheiro(0, None)]).is_err());
        let mut pix = dinheiro(1000, None);
        pix.forma = "pix".to_string();
        assert!(conferir(1000, 0, &[pix]).is_err());
    }

    #[test]
    fn pix_pela_chave_entra_no_total_sem_troco() {
        let mut pix = dinheiro(1000, None);
        pix.forma = "pix_chave".to_string();
        assert_eq!(
            conferir(3000, 2000, std::slice::from_ref(&pix)).map(|c| c.troco_centavos),
            Ok(0)
        );
        pix.valor_centavos = 1001;
        assert!(conferir(3000, 2000, &[pix]).is_err());
    }
}

/// Recebe pelo servidor o que falta de um pedido que já saiu da cozinha: a retirada no Caixa e a
/// entrega no acerto do entregador (D-125, D-126). Uma parte só, no caixa aberto deste aparelho,
/// pelas regras do PDV. O Pix pela chave entra confirmado: quem recebe conferiu no banco.
pub async fn receber_o_que_falta(
    tx: &mut AnyTransaction<'_>,
    loja: i64,
    venda_id: i64,
    usuario_id: i64,
    qualquer_caixa: bool,
    aparelho: &str,
    parte: Parte,
) -> laravel::Result<Result<(), String>> {
    let Some((uuid, falta)) = db::query!(
        tx,
        "SELECT v.uuid, (v.total_centavos + v.taxa_entrega_centavos + v.taxa_servico_centavos
                         - coalesce((SELECT sum(p.valor_centavos) FROM pagamentos p
                                     WHERE p.venda_id = v.id AND p.revertido_em IS NULL), 0))::int8
         FROM vendas v WHERE v.id = {venda_id}"
    )
    .select_as::<(laravel::str::Uuid, i64)>()
    .await?
    .into_iter()
    .next() else {
        return Ok(Err("Pedido não encontrado.".to_string()));
    };
    if falta <= 0 {
        return Ok(Ok(()));
    }
    let confirmado = (parte.forma == "pix_chave").then_some(true);
    let parte = Parte {
        valor_centavos: falta,
        confirmado,
        ..parte
    };
    let evento = EventoDoAparelho {
        id: laravel::str::uuid7(),
        loja,
        tipo: "pagamento_registrado".to_string(),
        aparelho: aparelho.to_string(),
        sequencia: 1,
        criado_em: laravel::time::Timestamp::now(),
        dados: serde_json::json!({ "venda": uuid, "partes": [parte] }),
    };
    registrar(tx, &evento, usuario_id, qualquer_caixa).await
}

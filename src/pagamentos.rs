//! Recebimento da venda (H38, RF-10 CA1 a CA4, RF-09 erro de caixa fechado). O pagamento chega pela
//! fila do aparelho como `pagamento_registrado`, com uma ou mais partes (pagamento misto). Só o
//! dinheiro pode passar do que falta, e a diferença vira troco.

use laravel::db::{self, AnyTransaction};
use serde::Deserialize;

use crate::sincronizacao::EventoDoAparelho;
use crate::vendas::reais;

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Parte {
    pub forma: String,
    /// Quanto da venda esta parte paga.
    pub valor_centavos: i64,
    /// Dinheiro entregue pelo cliente; o que passa do valor é troco. Vazio: o valor exato.
    pub recebido_centavos: Option<i64>,
    /// Cartão: "credito" ou "debito", digitado no PDV sem integração TEF.
    pub cartao_tipo: Option<String>,
    pub bandeira: Option<String>,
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
) -> laravel::Result<Result<(), String>> {
    let pagamento: Pagamento = match serde_json::from_value(evento.dados.clone()) {
        Ok(pagamento) => pagamento,
        Err(erro) => return Ok(Err(format!("Dados do pagamento inválidos: {erro}"))),
    };

    let aparelho = &evento.aparelho;
    let caixa = db::query!(
        tx,
        "SELECT id FROM caixas WHERE aparelho = {aparelho} AND fechado_em IS NULL"
    )
    .scalar::<i64>()
    .await?;
    let Some(caixa) = caixa else {
        return Ok(Err(
            "Caixa fechado: abra o caixa deste aparelho para receber.".to_string()
        ));
    };

    let uuid = pagamento.venda;
    let venda = db::query!(
        tx,
        "SELECT id, numero, total_centavos, situacao FROM vendas WHERE uuid = {uuid} FOR UPDATE"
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
    let ja_pago = db::query!(
        tx,
        "SELECT coalesce(sum(valor_centavos), 0)::bigint FROM pagamentos WHERE venda_id = {venda_id}"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);
    let conferido = match conferir(total, ja_pago, &pagamento.partes) {
        Ok(conferido) => conferido,
        Err(motivo) => return Ok(Err(motivo)),
    };

    let (loja, evento_id, feito_em) = (evento.loja, evento.id, evento.criado_em);
    for (posicao, parte) in pagamento.partes.iter().enumerate() {
        let numero_da_parte = posicao as i16 + 1;
        let (forma, valor) = (&parte.forma, parte.valor_centavos);
        let dinheiro = forma == "dinheiro";
        let recebido = dinheiro.then(|| parte.recebido_centavos.unwrap_or(valor));
        let troco = recebido.map_or(0, |recebido| recebido - valor);
        let cartao_tipo = (!dinheiro).then(|| parte.cartao_tipo.clone()).flatten();
        let bandeira = (!dinheiro)
            .then(|| parte.bandeira.as_deref().map(|bandeira| bandeira.trim().to_string()))
            .flatten();
        db::query!(
            tx,
            "INSERT INTO pagamentos
                 (tenant_id, venda_id, caixa_id, evento_id, parte, forma, valor_centavos, recebido_centavos,
                  troco_centavos, cartao_tipo, bandeira, usuario_id, feito_no_aparelho_em, created_at, updated_at)
             VALUES ({loja}, {venda_id}, {caixa}, {evento_id}, {numero_da_parte}, {forma}, {valor}, {recebido},
                     {troco}, {cartao_tipo}, {bandeira}, {usuario_id}, {feito_em}, now(), now())"
        )
        .insert()
        .await?;
    }
    if conferido.quitada {
        db::query!(
            tx,
            "UPDATE vendas SET situacao = 'paga', updated_at = now() WHERE id = {venda_id}"
        )
        .update()
        .await?;
    }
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
        }
    }

    fn cartao(valor: i64, tipo: &str, bandeira: &str) -> Parte {
        Parte {
            forma: "cartao".to_string(),
            valor_centavos: valor,
            recebido_centavos: None,
            cartao_tipo: Some(tipo.to_string()),
            bandeira: Some(bandeira.to_string()),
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
}

//! Movimentos do caixa (H37, RF-09 CA2 e CA3, RF-23 CA3): sangria e suprimento chegam pela fila do
//! aparelho como `movimento_caixa` e entram no caixa aberto desse aparelho.

use laravel::db::{self, AnyTransaction};
use serde::Deserialize;

use crate::sincronizacao::EventoDoAparelho;

#[derive(Debug, Deserialize)]
pub struct Movimento {
    pub tipo: String,
    pub valor_centavos: i64,
    pub motivo: Option<String>,
}

/// Regras do movimento: tipo conhecido, valor positivo e motivo de 1 a 140 letras.
pub fn conferir(movimento: &Movimento) -> Result<(), String> {
    if !matches!(movimento.tipo.as_str(), "sangria" | "suprimento") {
        return Err(format!("Movimento desconhecido: {}.", movimento.tipo));
    }
    if movimento.valor_centavos <= 0 {
        return Err("O valor precisa ser maior que zero.".to_string());
    }
    let motivo = movimento.motivo.as_deref().unwrap_or("").trim();
    if motivo.is_empty() {
        return Err("Informe o motivo.".to_string());
    }
    if motivo.chars().count() > 140 {
        return Err("O motivo passa de 140 letras.".to_string());
    }
    Ok(())
}

/// Caixa aberto do aparelho que a pessoa pode operar: o que ela abriu ou, para quem opera qualquer
/// caixa, o de outra pessoa (H40). `Ok(Err(motivo))` quando não há.
pub async fn caixa_do_aparelho(
    tx: &mut AnyTransaction<'_>,
    aparelho: &str,
    usuario_id: i64,
    qualquer_caixa: bool,
    fechado: &str,
) -> laravel::Result<Result<i64, String>> {
    let linhas = db::query!(
        tx,
        "SELECT id, usuario_id FROM caixas WHERE aparelho = {aparelho} AND fechado_em IS NULL"
    )
    .select()
    .await?;
    let Some(linha) = linhas.first() else {
        return Ok(Err(fechado.to_string()));
    };
    let (caixa, dono): (i64, i64) = (linha.try_get("id")?, linha.try_get("usuario_id")?);
    if dono != usuario_id && !qualquer_caixa {
        return Ok(Err(OUTRA_PESSOA.to_string()));
    }
    Ok(Ok(caixa))
}

pub const OUTRA_PESSOA: &str =
    "Este caixa foi aberto por outra pessoa: só ela, o gerente ou o proprietário operam nele.";

/// Grava o movimento no caixa aberto do aparelho do evento. `Ok(Err(motivo))` rejeita sem gravar.
pub async fn movimentar(
    tx: &mut AnyTransaction<'_>,
    evento: &EventoDoAparelho,
    usuario_id: i64,
    qualquer_caixa: bool,
) -> laravel::Result<Result<(), String>> {
    let movimento: Movimento = match serde_json::from_value(evento.dados.clone()) {
        Ok(movimento) => movimento,
        Err(erro) => return Ok(Err(format!("Dados do movimento inválidos: {erro}"))),
    };
    if let Err(motivo) = conferir(&movimento) {
        return Ok(Err(motivo));
    }

    let loja = evento.loja;
    let fechado = "Caixa fechado: abra o caixa deste aparelho antes de registrar sangria ou suprimento.";
    let caixa = match caixa_do_aparelho(tx, &evento.aparelho, usuario_id, qualquer_caixa, fechado).await? {
        Ok(caixa) => caixa,
        Err(motivo) => return Ok(Err(motivo)),
    };

    let (id, tipo, valor, feito_em) = (evento.id, &movimento.tipo, movimento.valor_centavos, evento.criado_em);
    let motivo = movimento.motivo.as_deref().unwrap_or("").trim();
    db::query!(
        tx,
        "INSERT INTO movimentos_do_caixa
             (tenant_id, caixa_id, evento_id, tipo, valor_centavos, motivo, usuario_id, feito_no_aparelho_em,
              created_at, updated_at)
         VALUES ({loja}, {caixa}, {id}, {tipo}, {valor}, {motivo}, {usuario_id}, {feito_em}, now(), now())"
    )
    .insert()
    .await?;
    Ok(Ok(()))
}

/// O que o sistema registrou no caixa, por forma (H39 CA1). O dinheiro soma o valor inicial, os
/// suprimentos e o recebido em dinheiro (já sem o troco) e tira as sangrias.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize)]
pub struct Registrado {
    pub dinheiro: i64,
    pub cartao: i64,
}

pub fn registrado(valor_inicial: i64, suprimentos: i64, sangrias: i64, em_dinheiro: i64, em_cartao: i64) -> Registrado {
    Registrado {
        dinheiro: valor_inicial + suprimentos - sangrias + em_dinheiro,
        cartao: em_cartao,
    }
}

#[derive(Debug, PartialEq)]
pub struct Conferencia {
    pub forma: &'static str,
    pub registrado: i64,
    pub conferido: i64,
    /// Positiva: sobrou; negativa: faltou (H39 CA2).
    pub diferenca: i64,
}

/// Conferência por forma; sem o valor conferido de alguma forma, não fecha (H39 CA3).
pub fn conferir_fechamento(
    registrado: Registrado,
    dinheiro: Option<i64>,
    cartao: Option<i64>,
) -> Result<Vec<Conferencia>, String> {
    let mut conferencias = Vec::with_capacity(2);
    for (forma, nome, registrado, conferido) in [
        ("dinheiro", "o dinheiro", registrado.dinheiro, dinheiro),
        ("cartao", "o cartão", registrado.cartao, cartao),
    ] {
        let Some(conferido) = conferido else {
            return Err(format!("Confira {nome} antes de fechar."));
        };
        if conferido < 0 {
            return Err("O valor conferido não pode ser negativo.".to_string());
        }
        conferencias.push(Conferencia {
            forma,
            registrado,
            conferido,
            diferenca: conferido - registrado,
        });
    }
    Ok(conferencias)
}

/// Valores registrados do caixa, somados no banco.
pub async fn registrado_no_caixa(tx: &mut AnyTransaction<'_>, caixa: i64) -> laravel::Result<Registrado> {
    let linhas = db::query!(
        tx,
        "SELECT c.valor_inicial_centavos AS inicial,
                coalesce((SELECT sum(valor_centavos) FROM movimentos_do_caixa
                          WHERE caixa_id = c.id AND tipo = 'suprimento'), 0)::bigint AS suprimentos,
                coalesce((SELECT sum(valor_centavos) FROM movimentos_do_caixa
                          WHERE caixa_id = c.id AND tipo = 'sangria'), 0)::bigint AS sangrias,
                coalesce((SELECT sum(valor_centavos) FROM pagamentos
                          WHERE caixa_id = c.id AND forma = 'dinheiro'), 0)::bigint AS dinheiro,
                coalesce((SELECT sum(valor_centavos) FROM pagamentos
                          WHERE caixa_id = c.id AND forma = 'cartao'), 0)::bigint AS cartao
         FROM caixas c WHERE c.id = {caixa}"
    )
    .select()
    .await?;
    let linha = linhas.first().ok_or_else(|| laravel::abort(404))?;
    Ok(registrado(
        linha.try_get("inicial")?,
        linha.try_get("suprimentos")?,
        linha.try_get("sangrias")?,
        linha.try_get("dinheiro")?,
        linha.try_get("cartao")?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registrado_em_dinheiro_soma_inicial_suprimento_e_recebido_e_tira_sangria() {
        assert_eq!(
            registrado(10000, 2000, 5000, 4300, 1700),
            Registrado {
                dinheiro: 11300,
                cartao: 1700
            }
        );
    }

    #[test]
    fn diferenca_por_forma_e_conferencia_incompleta() {
        let registrado = Registrado {
            dinheiro: 11300,
            cartao: 1700,
        };
        let conferencias = conferir_fechamento(registrado, Some(11000), Some(1750)).unwrap();
        assert_eq!(
            conferencias,
            [
                Conferencia {
                    forma: "dinheiro",
                    registrado: 11300,
                    conferido: 11000,
                    diferenca: -300
                },
                Conferencia {
                    forma: "cartao",
                    registrado: 1700,
                    conferido: 1750,
                    diferenca: 50
                },
            ]
        );
        assert_eq!(
            conferir_fechamento(registrado, Some(11300), None),
            Err("Confira o cartão antes de fechar.".to_string())
        );
        assert!(conferir_fechamento(registrado, None, Some(1700)).is_err());
        assert!(conferir_fechamento(registrado, Some(-1), Some(1700)).is_err());
    }

    fn movimento(tipo: &str, valor: i64, motivo: &str) -> Movimento {
        Movimento {
            tipo: tipo.to_string(),
            valor_centavos: valor,
            motivo: Some(motivo.to_string()),
        }
    }

    #[test]
    fn sangria_e_suprimento_exigem_valor_positivo_e_motivo() {
        assert_eq!(conferir(&movimento("sangria", 5000, "Depósito no banco")), Ok(()));
        assert_eq!(conferir(&movimento("suprimento", 1, "Troco")), Ok(()));
        assert!(conferir(&movimento("sangria", 0, "Depósito")).is_err());
        assert!(conferir(&movimento("suprimento", -100, "Troco")).is_err());
        assert_eq!(
            conferir(&movimento("sangria", 5000, "   ")),
            Err("Informe o motivo.".to_string())
        );
        assert!(conferir(&movimento("sangria", 5000, &"x".repeat(141))).is_err());
        assert!(conferir(&movimento("retirada", 5000, "Depósito")).is_err());
    }
}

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

/// Grava o movimento no caixa aberto do aparelho do evento. `Ok(Err(motivo))` rejeita sem gravar.
pub async fn movimentar(
    tx: &mut AnyTransaction<'_>,
    evento: &EventoDoAparelho,
    usuario_id: i64,
) -> laravel::Result<Result<(), String>> {
    let movimento: Movimento = match serde_json::from_value(evento.dados.clone()) {
        Ok(movimento) => movimento,
        Err(erro) => return Ok(Err(format!("Dados do movimento inválidos: {erro}"))),
    };
    if let Err(motivo) = conferir(&movimento) {
        return Ok(Err(motivo));
    }

    let (loja, aparelho) = (evento.loja, &evento.aparelho);
    let caixa = db::query!(
        tx,
        "SELECT id FROM caixas WHERE aparelho = {aparelho} AND fechado_em IS NULL"
    )
    .scalar::<i64>()
    .await?;
    let Some(caixa) = caixa else {
        return Ok(Err(
            "Caixa fechado: abra o caixa deste aparelho antes de registrar sangria ou suprimento.".to_string(),
        ));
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

#[cfg(test)]
mod tests {
    use super::*;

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

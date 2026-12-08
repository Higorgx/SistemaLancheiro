//! Financeiro mínimo da loja (RF-20): contas a pagar e a receber.

/// Divide o total em `parcelas` valores inteiros em centavos: a primeira leva o resto da divisão,
/// as demais ficam iguais. `None` quando alguma parcela ficaria sem valor.
pub fn dividir(total_centavos: i64, parcelas: i64) -> Option<(i64, i64)> {
    if parcelas < 1 || total_centavos < parcelas {
        return None;
    }
    let demais = total_centavos / parcelas;
    Some((total_centavos - demais * (parcelas - 1), demais))
}

/// Resultado de uma baixa: o saldo que resta e o status novo da conta.
#[derive(Debug, PartialEq, Eq)]
pub struct Baixa {
    pub saldo_restante: i64,
    pub status: &'static str,
}

/// Confere a baixa de `valor` numa conta de `total` com `pago` até agora e status `status`.
/// `Err` traz a mensagem para a pessoa: conta fechada, valor sem centavo ou acima do saldo (RF-20).
pub fn baixar(total: i64, pago: i64, status: &str, valor: i64) -> Result<Baixa, String> {
    match status {
        "cancelada" => return Err("Conta cancelada não recebe baixa.".into()),
        "quitada" => return Err("Esta conta já está quitada.".into()),
        _ => {}
    }
    let saldo = total - pago;
    if valor < 1 {
        return Err("O valor da baixa precisa ser maior que zero.".into());
    }
    if valor > saldo {
        return Err(format!(
            "A baixa passa do saldo da conta: restam R$ {},{:02}.",
            saldo / 100,
            saldo % 100
        ));
    }
    let saldo_restante = saldo - valor;
    let status = if saldo_restante == 0 { "quitada" } else { "parcial" };
    Ok(Baixa { saldo_restante, status })
}

#[cfg(test)]
mod tests {
    use super::{Baixa, baixar, dividir};

    #[test]
    fn baixa_parcial_deixa_saldo_e_a_ultima_quita() {
        assert_eq!(
            baixar(10000, 0, "aberta", 4000),
            Ok(Baixa {
                saldo_restante: 6000,
                status: "parcial"
            })
        );
        assert_eq!(
            baixar(10000, 4000, "parcial", 6000),
            Ok(Baixa {
                saldo_restante: 0,
                status: "quitada"
            })
        );
    }

    #[test]
    fn baixa_acima_do_saldo_ou_em_conta_fechada_e_recusada() {
        assert_eq!(
            baixar(10000, 4000, "parcial", 6001),
            Err("A baixa passa do saldo da conta: restam R$ 60,00.".into())
        );
        assert_eq!(
            baixar(10000, 0, "aberta", 0),
            Err("O valor da baixa precisa ser maior que zero.".into())
        );
        assert_eq!(
            baixar(10000, 10000, "quitada", 1),
            Err("Esta conta já está quitada.".into())
        );
        assert_eq!(
            baixar(10000, 0, "cancelada", 1),
            Err("Conta cancelada não recebe baixa.".into())
        );
    }

    #[test]
    fn parcelas_somam_o_total_com_o_resto_na_primeira() {
        assert_eq!(dividir(30000, 1), Some((30000, 30000)));
        assert_eq!(dividir(30000, 3), Some((10000, 10000)));
        assert_eq!(dividir(10000, 3), Some((3334, 3333)));
        let (primeira, demais) = dividir(99999, 7).unwrap();
        assert_eq!(primeira + demais * 6, 99999);
        assert_eq!(dividir(2, 3), None);
        assert_eq!(dividir(100, 0), None);
    }
}

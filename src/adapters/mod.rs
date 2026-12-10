//! Integrações substituíveis (D-06, arquitetura seção 11). Venda, caixa e estoque falam só com
//! os traits daqui; o provedor ativo vem da configuração (`config::services::Provedores`).
//! Até as Fases 12 e 13 só existe o provedor falso, que não usa rede nem credencial.

pub mod cobranca;
pub mod fiscal;
pub mod mercado_pago;
pub mod pagamentos;
pub mod whatsapp;

use sha2::{Digest, Sha256};

fn resumo(partes: &[&str]) -> String {
    let mut hash = Sha256::new();
    for parte in partes {
        hash.update(parte.as_bytes());
        hash.update([0]);
    }
    hex::encode(hash.finalize())
}

fn provedor_desconhecido(tipo: &str, nome: &str) -> laravel::Error {
    laravel::Error::msg(format!(
        "provedor {tipo} \"{nome}\" não está disponível; use \"falso\" até a integração real"
    ))
}

/// Compara sem parar no primeiro byte diferente, para o tempo não revelar quanto da assinatura acertou.
pub(crate) fn iguais_em_tempo_constante(a: &str, b: &str) -> bool {
    a.len() == b.len()
        && a.bytes()
            .zip(b.bytes())
            .fold(0, |diferenca, (x, y)| diferenca | (x ^ y))
            == 0
}

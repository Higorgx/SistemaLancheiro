//! Pix e link de pagamento (RF-11, arquitetura 11.2).

use std::collections::HashMap;
use std::sync::Mutex;

use laravel::str::Uuid;
use serde::{Deserialize, Serialize};

use sha2::{Digest, Sha256};

use super::{provedor_desconhecido, resumo};
use crate::config::services::Provedores;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FormaCobranca {
    Pix,
    Link,
}

/// Pedido de cobrança. A chave de idempotência vem do sistema: repetir o pedido não cria outra cobrança.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PedidoCobranca {
    pub chave_idempotencia: Uuid,
    pub forma: FormaCobranca,
    pub valor_centavos: i64,
    pub descricao: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EstadoCobranca {
    Pendente,
    Paga,
    Cancelada,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cobranca {
    pub id_externo: String,
    pub pedido: PedidoCobranca,
    pub estado: EstadoCobranca,
    /// Código Pix copia e cola ou endereço do link, conforme a forma.
    pub codigo: String,
}

#[allow(async_fn_in_trait)]
pub trait ProvedorPagamento {
    async fn criar_cobranca(&self, pedido: &PedidoCobranca) -> laravel::Result<Cobranca>;
    async fn consultar(&self, id_externo: &str) -> laravel::Result<Cobranca>;
    async fn cancelar(&self, id_externo: &str) -> laravel::Result<Cobranca>;
    /// Confere a assinatura do webhook com o segredo da loja.
    fn verificar_webhook(&self, corpo: &[u8], assinatura: &str, segredo: &str) -> bool;
}

/// Provedor falso determinístico, sem rede, com as cobranças em memória.
#[derive(Default)]
pub struct PagamentoFalso {
    cobrancas: Mutex<HashMap<String, Cobranca>>,
}

impl PagamentoFalso {
    /// Assinatura que o provedor falso põe nos webhooks que simula.
    /// O resumo cobre os bytes do corpo como chegaram: corpos diferentes nunca dão a mesma assinatura.
    pub fn assinar(corpo: &[u8], segredo: &str) -> String {
        let mut hash = Sha256::new();
        hash.update(b"webhook\0");
        hash.update(segredo.as_bytes());
        hash.update([0]);
        hash.update(corpo);
        hex::encode(hash.finalize())
    }

    fn alterar(
        &self,
        id_externo: &str,
        mudar: impl FnOnce(&mut Cobranca) -> laravel::Result<()>,
    ) -> laravel::Result<Cobranca> {
        let mut cobrancas = self
            .cobrancas
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner());
        let cobranca = cobrancas
            .get_mut(id_externo)
            .ok_or_else(|| laravel::Error::msg(format!("cobrança {id_externo} não encontrada")))?;
        mudar(cobranca)?;
        Ok(cobranca.clone())
    }
}

impl ProvedorPagamento for PagamentoFalso {
    async fn criar_cobranca(&self, pedido: &PedidoCobranca) -> laravel::Result<Cobranca> {
        if pedido.valor_centavos <= 0 {
            return Err(laravel::Error::msg("valor da cobrança precisa ser maior que zero"));
        }
        let id_externo = format!(
            "falso_{}",
            &resumo(&["cobranca", &pedido.chave_idempotencia.to_string()])[..24]
        );
        let mut cobrancas = self
            .cobrancas
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner());
        if let Some(existente) = cobrancas.get(&id_externo) {
            if existente.pedido != *pedido {
                return Err(laravel::Error::msg(
                    "chave de idempotência já usada em outra cobrança com dados diferentes",
                ));
            }
            return Ok(existente.clone());
        }
        let codigo = match pedido.forma {
            FormaCobranca::Pix => format!("PIX-FALSO-{id_externo}"),
            FormaCobranca::Link => format!("https://pagamento.invalid/{id_externo}"),
        };
        let cobranca = Cobranca {
            id_externo: id_externo.clone(),
            pedido: pedido.clone(),
            estado: EstadoCobranca::Pendente,
            codigo,
        };
        cobrancas.insert(id_externo, cobranca.clone());
        Ok(cobranca)
    }

    async fn consultar(&self, id_externo: &str) -> laravel::Result<Cobranca> {
        self.alterar(id_externo, |_| Ok(()))
    }

    async fn cancelar(&self, id_externo: &str) -> laravel::Result<Cobranca> {
        self.alterar(id_externo, |cobranca| match cobranca.estado {
            EstadoCobranca::Paga => Err(laravel::Error::msg("cobrança paga não pode ser cancelada")),
            _ => {
                cobranca.estado = EstadoCobranca::Cancelada;
                Ok(())
            }
        })
    }

    fn verificar_webhook(&self, corpo: &[u8], assinatura: &str, segredo: &str) -> bool {
        !segredo.is_empty() && iguais_em_tempo_constante(&Self::assinar(corpo, segredo), assinatura)
    }
}

/// Provedor de pagamento da configuração (`PAGAMENTO_PROVEDOR`, padrão `falso`).
pub fn provedor_configurado(provedores: &Provedores) -> laravel::Result<PagamentoFalso> {
    match provedores.pagamento.as_str() {
        "falso" => Ok(PagamentoFalso::default()),
        outro => Err(provedor_desconhecido("de pagamento", outro)),
    }
}

/// Compara sem parar no primeiro byte diferente, para o tempo não revelar quanto da assinatura acertou.
fn iguais_em_tempo_constante(a: &str, b: &str) -> bool {
    a.len() == b.len()
        && a.bytes()
            .zip(b.bytes())
            .fold(0, |diferenca, (x, y)| diferenca | (x ^ y))
            == 0
}

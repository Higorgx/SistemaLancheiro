//! Cobrança das mensalidades das lojas pela plataforma (H153; o Asaas real é a H159, depois da
//! PU-004). O dinheiro é do dono do Lancheiro: a credencial fica no `.env`, nunca em tabela de loja.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use serde::{Deserialize, Serialize};

use super::{iguais_em_tempo_constante, provedor_desconhecido};
use crate::config::services::Provedores;

pub struct PedidoDeAssinatura {
    pub loja_id: i64,
    pub nome_da_loja: String,
    pub email_do_dono: String,
    pub plano: String,
    pub valor_centavos: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EstadoDaCobranca {
    Pendente,
    Paga,
    Vencida,
    Estornada,
    Cancelada,
}

impl EstadoDaCobranca {
    pub fn chave(self) -> &'static str {
        match self {
            EstadoDaCobranca::Pendente => "pendente",
            EstadoDaCobranca::Paga => "paga",
            EstadoDaCobranca::Vencida => "vencida",
            EstadoDaCobranca::Estornada => "estornada",
            EstadoDaCobranca::Cancelada => "cancelada",
        }
    }
}

/// Cobrança como o provedor a conhece. É ela, e não o corpo do webhook, que muda a assinatura.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CobrancaExterna {
    pub id: String,
    pub assinatura: String,
    pub valor_centavos: i64,
    /// AAAA-MM-DD.
    pub vencimento: String,
    pub estado: EstadoDaCobranca,
}

#[allow(async_fn_in_trait)]
pub trait ProvedorDeCobranca {
    /// Cria cliente e assinatura mensal; devolve o id da assinatura no provedor.
    async fn assinar(&self, pedido: &PedidoDeAssinatura) -> laravel::Result<String>;
    async fn mudar_plano(&self, assinatura: &str, plano: &str, valor_centavos: i64) -> laravel::Result<()>;
    async fn consultar_cobranca(&self, id: &str) -> laravel::Result<Option<CobrancaExterna>>;
    /// Confere o token do cabeçalho do webhook com o token cadastrado.
    fn verificar_webhook(&self, token_recebido: &str, token_esperado: &str) -> bool {
        token_esperado.len() >= 32 && iguais_em_tempo_constante(token_recebido, token_esperado)
    }
}

// O provedor falso guarda tudo no processo, para o teste simular o lado do provedor.
static ASSINATURAS: Mutex<Option<HashMap<String, (String, i64)>>> = Mutex::new(None);
static COBRANCAS: Mutex<Option<HashMap<String, CobrancaExterna>>> = Mutex::new(None);

/// Provedor falso, sem rede: assinatura `assinatura_falsa_{loja}` e cobranças lançadas pelo teste.
#[derive(Default)]
pub struct CobrancaFalsa;

impl CobrancaFalsa {
    /// Simula o provedor criando ou mudando uma cobrança (o que o Asaas faria antes do webhook).
    pub fn lancar(cobranca: CobrancaExterna) {
        let mut cobrancas = COBRANCAS.lock().unwrap_or_else(PoisonError::into_inner);
        cobrancas.get_or_insert_default().insert(cobranca.id.clone(), cobranca);
    }

    /// Plano e valor que o provedor falso tem para a assinatura.
    pub fn assinatura(id: &str) -> Option<(String, i64)> {
        ASSINATURAS
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()?
            .get(id)
            .cloned()
    }
}

impl ProvedorDeCobranca for CobrancaFalsa {
    async fn assinar(&self, pedido: &PedidoDeAssinatura) -> laravel::Result<String> {
        let id = format!("assinatura_falsa_{}", pedido.loja_id);
        let mut assinaturas = ASSINATURAS.lock().unwrap_or_else(PoisonError::into_inner);
        assinaturas
            .get_or_insert_default()
            .insert(id.clone(), (pedido.plano.clone(), pedido.valor_centavos));
        Ok(id)
    }

    async fn mudar_plano(&self, assinatura: &str, plano: &str, valor_centavos: i64) -> laravel::Result<()> {
        let mut assinaturas = ASSINATURAS.lock().unwrap_or_else(PoisonError::into_inner);
        let registro = assinaturas
            .get_or_insert_default()
            .get_mut(assinatura)
            .ok_or_else(|| laravel::Error::msg(format!("assinatura {assinatura} não existe no provedor")))?;
        *registro = (plano.to_string(), valor_centavos);
        Ok(())
    }

    async fn consultar_cobranca(&self, id: &str) -> laravel::Result<Option<CobrancaExterna>> {
        let cobrancas = COBRANCAS.lock().unwrap_or_else(PoisonError::into_inner);
        Ok(cobrancas.as_ref().and_then(|todas| todas.get(id).cloned()))
    }
}

/// Provedor de cobrança da configuração (`COBRANCA_PROVEDOR`, padrão `falso`).
pub fn provedor_configurado(provedores: &Provedores) -> laravel::Result<CobrancaFalsa> {
    match provedores.cobranca.as_str() {
        "falso" => Ok(CobrancaFalsa),
        outro => Err(provedor_desconhecido("cobrança", outro)),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn webhook_sem_token_cadastrado_ou_com_token_curto_nunca_passa() {
        let falso = CobrancaFalsa;
        assert!(!falso.verificar_webhook("", ""));
        assert!(!falso.verificar_webhook("curto", "curto"));
        let token = "t".repeat(32);
        assert!(falso.verificar_webhook(&token, &token));
        assert!(!falso.verificar_webhook(&"x".repeat(32), &token));
    }
}

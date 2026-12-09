//! Canal de WhatsApp (RF-17, D-17). API oficial e serviço por QR Code ficam atrás do mesmo trait:
//! o backend decide tudo e o provedor só envia mensagem e assina o que recebe.

use std::sync::Mutex;

use hmac::{Hmac, KeyInit, Mac};
use laravel::http::client;
use sha2::{Digest, Sha256};

use super::{iguais_em_tempo_constante, provedor_desconhecido};
use crate::config::services::{Provedores, ServicoWhatsApp};

#[allow(async_fn_in_trait)]
pub trait ProvedorWhatsApp {
    async fn enviar(&self, telefone: &str, texto: &str) -> laravel::Result<()>;
    /// Confere a assinatura do webhook com o segredo da loja.
    fn verificar_webhook(&self, corpo: &[u8], assinatura: &str, segredo: &str) -> bool;
}

/// Provedor falso, sem rede: guarda as mensagens enviadas em memória.
#[derive(Default)]
pub struct WhatsAppFalso {
    pub enviadas: Mutex<Vec<(String, String)>>,
}

impl WhatsAppFalso {
    /// Assinatura que o provedor falso põe nos webhooks que simula.
    pub fn assinar(corpo: &[u8], segredo: &str) -> String {
        let mut hash = Sha256::new();
        hash.update(b"whatsapp\0");
        hash.update(segredo.as_bytes());
        hash.update([0]);
        hash.update(corpo);
        hex::encode(hash.finalize())
    }
}

impl ProvedorWhatsApp for WhatsAppFalso {
    async fn enviar(&self, telefone: &str, texto: &str) -> laravel::Result<()> {
        self.enviadas
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .push((telefone.to_string(), texto.to_string()));
        Ok(())
    }

    fn verificar_webhook(&self, corpo: &[u8], assinatura: &str, segredo: &str) -> bool {
        !segredo.is_empty() && iguais_em_tempo_constante(&Self::assinar(corpo, segredo), assinatura)
    }
}

/// Provedor de WhatsApp da configuração (`WHATSAPP_PROVEDOR`, padrão `falso`).
pub fn provedor_configurado(provedores: &Provedores) -> laravel::Result<WhatsAppFalso> {
    match provedores.whatsapp.as_str() {
        "falso" => Ok(WhatsAppFalso::default()),
        outro => Err(provedor_desconhecido("de WhatsApp", outro)),
    }
}

/// Modo por QR Code: fala com o serviço local (`servicos/whatsapp`), que assina com HMAC-SHA256.
pub struct WhatsAppPorQrCode {
    pub loja: i64,
    pub servico: ServicoWhatsApp,
}

impl WhatsAppPorQrCode {
    pub fn da_loja(loja: i64) -> Self {
        Self {
            loja,
            servico: laravel::config().section::<ServicoWhatsApp>().clone(),
        }
    }

    pub fn assinar(corpo: &[u8], segredo: &str) -> String {
        let mut mac =
            Hmac::<Sha256>::new_from_slice(segredo.as_bytes()).expect("HMAC aceita chave de qualquer tamanho");
        mac.update(corpo);
        hex::encode(mac.finalize().into_bytes())
    }

    fn endereco(&self, recurso: &str) -> String {
        format!(
            "{}/lojas/{}/{recurso}",
            self.servico.url.trim_end_matches('/'),
            self.loja
        )
    }

    /// Chama o serviço com o segredo compartilhado; serviço fora do ar ou recusa viram erro.
    pub async fn chamar(
        &self,
        metodo: &str,
        recurso: &str,
        corpo: serde_json::Value,
    ) -> laravel::Result<serde_json::Value> {
        let endereco = self.endereco(recurso);
        let pedido = match metodo {
            "GET" => client::get(&endereco),
            "DELETE" => client::delete(&endereco),
            _ => client::post(&endereco).json(corpo),
        };
        let resposta = pedido.header("x-lancheiro-segredo", &self.servico.segredo).await?;
        if !resposta.successful() {
            return Err(laravel::Error::msg(format!(
                "serviço de WhatsApp respondeu {}",
                resposta.status()
            )));
        }
        Ok(resposta.json()?)
    }
}

impl ProvedorWhatsApp for WhatsAppPorQrCode {
    async fn enviar(&self, telefone: &str, texto: &str) -> laravel::Result<()> {
        self.chamar(
            "POST",
            "mensagem",
            serde_json::json!({ "telefone": telefone, "texto": texto }),
        )
        .await
        .map(|_| ())
    }

    fn verificar_webhook(&self, corpo: &[u8], assinatura: &str, segredo: &str) -> bool {
        !segredo.is_empty() && iguais_em_tempo_constante(&Self::assinar(corpo, segredo), assinatura)
    }
}

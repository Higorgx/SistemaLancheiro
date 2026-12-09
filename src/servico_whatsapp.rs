//! Cliente do serviço próprio de WhatsApp por QR Code (`servicos/whatsapp`, D-17). Fica fora de
//! `src/adapters`, que guarda só a interface e os provedores falsos, sem rede (H13 CA2 e CA4).

use hmac::{Hmac, KeyInit, Mac};
use laravel::http::client;
use sha2::Sha256;

use crate::adapters::iguais_em_tempo_constante;
use crate::adapters::whatsapp::ProvedorWhatsApp;
use crate::config::services::ServicoWhatsApp;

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

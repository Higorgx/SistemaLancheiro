use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

/// Provedores das integrações substituíveis (D-06). Só `falso` existe até as Fases 12 e 13.
#[derive(Debug, Clone, Section)]
pub struct Provedores {
    #[env("FISCAL_PROVEDOR", default = "falso")]
    pub fiscal: String,
    #[env("PAGAMENTO_PROVEDOR", default = "falso")]
    pub pagamento: String,
    #[env("WHATSAPP_PROVEDOR", default = "falso")]
    pub whatsapp: String,
    /// Cobrança das mensalidades das lojas (H153; `asaas` na H159).
    #[env("COBRANCA_PROVEDOR", default = "falso")]
    pub cobranca: String,
    /// Token que o provedor manda no cabeçalho do webhook de cobrança; vazio recusa todo webhook.
    #[env("COBRANCA_WEBHOOK_TOKEN", default = "")]
    pub cobranca_webhook_token: String,
}

/// Endereços dos balanceadores na frente da aplicação, separados por vírgula (`10.0.0.0/8`).
/// Sem eles, o IP de quem acessa seria o do balanceador e o bloqueio de login valeria para todos.
#[derive(Debug, Clone, Section)]
pub struct Rede {
    #[env("PROXIES_CONFIAVEIS", separator = ",", default = Vec::new())]
    pub proxies_confiaveis: Vec<String>,
}

/// Serviço de WhatsApp por QR Code (`servicos/whatsapp`, D-17): só escuta no endereço local.
#[derive(Debug, Clone, Section)]
pub struct ServicoWhatsApp {
    #[env("WHATSAPP_SERVICO_URL", default = "http://127.0.0.1:3456")]
    pub url: String,
    #[env("WHATSAPP_SERVICO_SEGREDO", default = "")]
    pub segredo: String,
}

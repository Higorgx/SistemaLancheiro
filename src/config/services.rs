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
}

/// Endereços dos balanceadores na frente da aplicação, separados por vírgula (`10.0.0.0/8`).
/// Sem eles, o IP de quem acessa seria o do balanceador e o bloqueio de login valeria para todos.
#[derive(Debug, Clone, Section)]
pub struct Rede {
    #[env("PROXIES_CONFIAVEIS", separator = ",", default = Vec::new())]
    pub proxies_confiaveis: Vec<String>,
}

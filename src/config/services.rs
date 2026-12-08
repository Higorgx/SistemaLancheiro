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
}

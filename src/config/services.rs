use laravel::config::Section;

#[derive(Clone, Section)]
pub struct ReportLimits {
    #[env("REPORT_LIMIT_SECRET", required)]
    pub secret: String,
    #[env("TRUSTED_PROXIES")]
    pub trusted_proxies: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

use laravel::config::Section;

#[derive(Clone, Section)]
pub struct Turnstile {
    #[env("TURNSTILE_SITE_KEY", default = "0x4AAAAAAGdhadP3FhrDf5X7")]
    pub site_key: String,
    #[env("TURNSTILE_SECRET_KEY", default = "")]
    pub secret_key: String,
    #[env("TURNSTILE_HOSTNAMES", default = "theybanned.me")]
    pub hostnames: String,
}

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

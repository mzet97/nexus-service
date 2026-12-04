use laravel::config::Section;

#[derive(Debug, Clone, Section)]
/// Sentry.
pub struct Sentry {
    #[env("SENTRY_DSN")]
    /// Dsn.
    pub dsn: Option<String>,
}

/// Stripe credentials (test or live). Read through the framework's
/// typed config — never std::env, which the framework does not populate
/// from .env. Secrets are never logged.
#[derive(Debug, Clone, Section)]
pub struct Stripe {
    #[env("STRIPE_SECRET_KEY")]
    /// Secret key.
    pub secret_key: Option<String>,

    #[env("STRIPE_PUBLISHABLE_KEY")]
    /// Publishable key.
    pub publishable_key: Option<String>,

    #[env("STRIPE_WEBHOOK_SECRET")]
    /// Webhook secret.
    pub webhook_secret: Option<String>,

    #[env("STRIPE_BASE_URL")]
    /// Base url.
    pub base_url: Option<String>,
}

#[derive(Debug, Clone, Section)]
/// Asaas.
pub struct Asaas {
    #[env("ASAAS_API_KEY")]
    /// Api key.
    pub api_key: Option<String>,

    #[env("ASAAS_BASE_URL")]
    /// Base url.
    pub base_url: Option<String>,
}

/// Merchant-of-record product page (Gumroad). When unset, the landing
/// falls back to the download/early-access path — never a dead checkout.
#[derive(Debug, Clone, Section)]
pub struct Commerce {
    #[env("GUMROAD_PRODUCT_URL")]
    /// Gumroad url.
    pub gumroad_url: Option<String>,
}

#[derive(Debug, Clone, Section)]
/// Ai.
pub struct Ai {
    #[env("AI_PROVIDER")]
    /// Provider.
    pub provider: Option<String>,

    #[env("AI_BASE_URL")]
    /// Base url.
    pub base_url: Option<String>,

    #[env("AI_API_KEY")]
    /// Api key.
    pub api_key: Option<String>,

    #[env("AI_MODEL")]
    /// Model.
    pub model: Option<String>,
}

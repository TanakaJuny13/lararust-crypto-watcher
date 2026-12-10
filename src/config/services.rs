use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

// No `Debug`, so the API key can't end up in a log...
#[derive(Clone, Section)]
pub struct CoinGecko {
    #[env("COINGECKO_BASE_URL", default = "https://api.coingecko.com/api/v3")]
    pub base_url: String,

    #[env("COINGECKO_API_KEY")]
    pub api_key: Option<String>,

    #[env("PRICE_REFRESH_MINUTES", default = 5)]
    pub refresh_minutes: u32,
}

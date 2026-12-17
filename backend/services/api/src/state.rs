use std::sync::Arc;
use std::time::Duration;

use toph_persistence::Store;
use toph_security::{RateLimiter, TurnstileVerifier};

use crate::config::Config;

#[derive(Clone)]
pub struct AppState {
    pub store: Store,
    pub config: Arc<Config>,
    pub turnstile: TurnstileVerifier,
    pub http: reqwest::Client,
    pub rate_limiter: RateLimiter,
}

impl AppState {
    pub fn new(store: Store, config: Config) -> Self {
        let turnstile = TurnstileVerifier::new(
            config.turnstile_secret_key.clone(),
            config.turnstile_verify_url.clone(),
            !config.is_production(),
        );
        let rate_limiter = RateLimiter::new(config.rate_limit_per_minute, Duration::from_secs(60));
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        Self {
            store,
            config: Arc::new(config),
            turnstile,
            http,
            rate_limiter,
        }
    }
}

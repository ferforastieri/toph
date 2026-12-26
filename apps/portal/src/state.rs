use crate::api::Backend;
use std::path::PathBuf;

#[derive(Clone)]
pub struct AppState {
    pub backend: Backend,
    pub bind_addr: String,
    pub site_url: String,
    pub certificate_digest: String,
    pub public_dir: PathBuf,
    pub turnstile_site_key: Option<String>,
    pub secure_cookies: bool,
    pub environment: String,
}

impl AppState {
    pub fn from_env() -> Self {
        let environment = env_or("TOPH_ENVIRONMENT", "development");
        let is_production = environment.eq_ignore_ascii_case("production");
        let api_url = env_or("TOPH_API_INTERNAL_URL", "http://127.0.0.1:8080");
        let turnstile_site_key = env_opt("TOPH_TURNSTILE_SITE_KEY")
            .or_else(|| env_opt("NEXT_PUBLIC_TURNSTILE_SITE_KEY"));
        let secure_cookies =
            is_production || env_or("TOPH_SECURE_COOKIES", "false").eq_ignore_ascii_case("true");
        Self {
            certificate_digest: if is_production {
                String::new()
            } else {
                env_or("GAME_CERT_DIGEST", "")
            },
            backend: Backend::new(api_url),
            bind_addr: env_or("TOPH_BIND_ADDR", "0.0.0.0:3000"),
            site_url: env_or("TOPH_SITE_URL", "https://toph.vira.ia.br")
                .trim_end_matches('/')
                .to_string(),
            public_dir: PathBuf::from(env_or("TOPH_PORTAL_PUBLIC_DIR", "public")),
            turnstile_site_key: turnstile_site_key.filter(|value| !value.trim().is_empty()),
            secure_cookies,
            environment,
        }
    }

    pub fn is_production(&self) -> bool {
        self.environment.eq_ignore_ascii_case("production")
    }
}

fn env_or(key: &str, default: &str) -> String {
    env_opt(key).unwrap_or_else(|| default.to_string())
}

fn env_opt(key: &str) -> Option<String> {
    std::env::var(key)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

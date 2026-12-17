use std::env;

pub const DEV_DOWNLOAD_SIGNING_KEY: &str = "BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc=";

#[derive(Debug, Clone)]
pub struct DownloadConfig {
    pub bind_addr: String,
    pub environment: String,
    pub download_signing_key: String,
    pub upstream_base_url: Option<String>,
    pub r2_endpoint: Option<String>,
    pub r2_bucket: String,
    pub r2_region: String,
    pub r2_access_key_id: Option<String>,
    pub r2_secret_access_key: Option<String>,
    pub rate_limit_per_minute: u32,
}

impl DownloadConfig {
    pub fn from_env() -> Result<Self, String> {
        let environment = env_or("TOPH_ENVIRONMENT", "development");
        let config = Self {
            bind_addr: env_or("TOPH_BIND_ADDR", "0.0.0.0:8082"),
            environment,
            download_signing_key: env_or(
                "DOWNLOAD_AUTHORIZATION_SIGNING_KEY",
                DEV_DOWNLOAD_SIGNING_KEY,
            ),
            upstream_base_url: env_opt("DOWNLOAD_UPSTREAM_URL"),
            r2_endpoint: env_opt("R2_ENDPOINT"),
            r2_bucket: env_or("R2_BUCKET", "toph-releases"),
            r2_region: env_or("R2_REGION", "auto"),
            r2_access_key_id: env_opt("R2_ACCESS_KEY_ID"),
            r2_secret_access_key: env_opt("R2_SECRET_ACCESS_KEY"),
            rate_limit_per_minute: env_or("DOWNLOAD_RATE_LIMIT_PER_MINUTE", "600")
                .parse::<u32>()
                .map_err(|_| {
                    "DOWNLOAD_RATE_LIMIT_PER_MINUTE must be a positive integer".to_string()
                })?
                .max(1),
        };
        if config.environment.eq_ignore_ascii_case("production") {
            if config.download_signing_key == DEV_DOWNLOAD_SIGNING_KEY {
                return Err("DOWNLOAD_AUTHORIZATION_SIGNING_KEY must be set in production".into());
            }
            if config.r2_endpoint.is_none()
                || config.r2_access_key_id.is_none()
                || config.r2_secret_access_key.is_none()
            {
                return Err("R2_ENDPOINT, R2_ACCESS_KEY_ID and R2_SECRET_ACCESS_KEY are required in production".into());
            }
        }
        Ok(config)
    }

    pub fn test(upstream_base_url: String, signing_key: String) -> Self {
        Self {
            bind_addr: "127.0.0.1:0".into(),
            environment: "test".into(),
            download_signing_key: signing_key,
            upstream_base_url: Some(upstream_base_url),
            r2_endpoint: None,
            r2_bucket: "toph-releases".into(),
            r2_region: "auto".into(),
            r2_access_key_id: None,
            r2_secret_access_key: None,
            rate_limit_per_minute: 10_000,
        }
    }
}

fn env_or(key: &str, default: &str) -> String {
    env_opt(key).unwrap_or_else(|| default.to_string())
}

fn env_opt(key: &str) -> Option<String> {
    env::var(key)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

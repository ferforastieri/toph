use std::env;

use toph_persistence::SurrealConfig;
use toph_releases::decode_download_key;

pub const DEV_GAME_TICKET_KEY: &str = "dev-game-ticket-signing-key-change-me-please";
pub const DEV_DOWNLOAD_KEY: &str = "BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc=";

#[derive(Debug, Clone)]
pub struct GameServerConfig {
    pub id: String,
    pub name: String,
    pub region: String,
    pub login_endpoint: String,
    pub available: bool,
    pub maintenance_message: Option<String>,
}

impl Default for GameServerConfig {
    fn default() -> Self {
        Self {
            id: "toph-alpha".into(),
            name: "Toph Alpha".into(),
            region: "BR".into(),
            login_endpoint: "https://127.0.0.1:4433".into(),
            available: true,
            maintenance_message: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Config {
    pub bind_addr: String,
    pub environment: String,
    pub surreal: SurrealConfig,
    pub game_ticket_signing_key: String,
    pub download_signing_key_base64: String,
    pub turnstile_secret_key: Option<String>,
    pub turnstile_verify_url: Option<String>,
    pub release_channel_url: Option<String>,
    pub game_server: GameServerConfig,
    pub routes: toph_protocol::play::RealmRoutes,
    pub rate_limit_per_minute: u32,
    pub allowed_origins: Vec<String>,
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        let environment = env_or("TOPH_ENVIRONMENT", "development");
        let endpoint = env_or("SURREALDB_ENDPOINT", "memory");
        let is_memory = endpoint == "memory" || endpoint == "mem://";
        let surreal = SurrealConfig {
            endpoint,
            namespace: env_or("SURREALDB_NAMESPACE", "toph"),
            database: env_or("SURREALDB_DATABASE", "toph"),
            username: env_opt("SURREALDB_USERNAME").or_else(|| (!is_memory).then(|| "root".into())),
            password: env_opt("SURREALDB_PASSWORD").or_else(|| (!is_memory).then(|| "root".into())),
        };
        let game_ticket_signing_key = env_or("GAME_TICKET_SIGNING_KEY", DEV_GAME_TICKET_KEY);
        let download_signing_key_base64 =
            env_or("DOWNLOAD_AUTHORIZATION_SIGNING_KEY", DEV_DOWNLOAD_KEY);
        let turnstile_secret_key = env_opt("TURNSTILE_SECRET_KEY");
        let allowed_origins = env_or("ALLOWED_ORIGINS", "https://toph.vira.ia.br")
            .split(',')
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
            .collect();
        let rate_limit_per_minute = env_or("RATE_LIMIT_PER_MINUTE", "120")
            .parse::<u32>()
            .map_err(|_| "RATE_LIMIT_PER_MINUTE must be a positive integer".to_string())?
            .max(1);

        let config = Self {
            bind_addr: env_or("TOPH_BIND_ADDR", "0.0.0.0:8080"),
            routes: toph_protocol::play::RealmRoutes::parse(
                &env_or("GAME_REALM_ROUTES", ""),
                environment.eq_ignore_ascii_case("production"),
            )?,
            environment,
            surreal,
            game_ticket_signing_key,
            download_signing_key_base64,
            turnstile_secret_key,
            turnstile_verify_url: env_opt("TURNSTILE_VERIFY_URL"),
            release_channel_url: env_opt("CLIENT_RELEASE_CHANNEL_URL"),
            game_server: GameServerConfig {
                id: env_or("GAME_SERVER_ID", "toph-alpha"),
                name: env_or("GAME_SERVER_NAME", "Toph Alpha"),
                region: env_or("GAME_SERVER_REGION", "BR"),
                login_endpoint: env_or("GAME_SERVER_LOGIN_ENDPOINT", "https://127.0.0.1:4433"),
                available: env_or("GAME_SERVER_AVAILABLE", "true").eq_ignore_ascii_case("true"),
                maintenance_message: env_opt("GAME_SERVER_MAINTENANCE_MESSAGE"),
            },
            rate_limit_per_minute,
            allowed_origins,
        };
        config.validate()?;
        Ok(config)
    }

    pub fn test() -> Self {
        Self {
            bind_addr: "127.0.0.1:0".into(),
            environment: "test".into(),
            surreal: SurrealConfig::memory(),
            game_ticket_signing_key: DEV_GAME_TICKET_KEY.into(),
            download_signing_key_base64: DEV_DOWNLOAD_KEY.into(),
            turnstile_secret_key: None,
            turnstile_verify_url: None,
            release_channel_url: None,
            game_server: GameServerConfig::default(),
            routes: Default::default(),
            rate_limit_per_minute: 10_000,
            allowed_origins: vec!["https://toph.vira.ia.br".into()],
        }
    }

    pub fn is_production(&self) -> bool {
        self.environment.eq_ignore_ascii_case("production")
    }

    fn validate(&self) -> Result<(), String> {
        if self.is_production() {
            if self.surreal.endpoint == "memory" || self.surreal.endpoint == "mem://" {
                return Err(
                    "SURREALDB_ENDPOINT must point to a SurrealDB server in production".into(),
                );
            }
            if self.game_ticket_signing_key == DEV_GAME_TICKET_KEY
                || self.game_ticket_signing_key.len() < 32
            {
                return Err("GAME_TICKET_SIGNING_KEY must be a strong value in production".into());
            }
            if self.download_signing_key_base64 == DEV_DOWNLOAD_KEY {
                return Err("DOWNLOAD_AUTHORIZATION_SIGNING_KEY must be set in production".into());
            }
            if self
                .turnstile_secret_key
                .as_deref()
                .is_none_or(|value| value.trim().is_empty())
            {
                return Err("TURNSTILE_SECRET_KEY is required in production".into());
            }
        }
        if !toph_protocol::play::valid_endpoint(
            &self.game_server.login_endpoint,
            self.is_production(),
        ) {
            return Err("GAME_SERVER_LOGIN_ENDPOINT must be an HTTPS WebTransport URL".into());
        }
        decode_download_key(&self.download_signing_key_base64).map_err(|_| {
            "DOWNLOAD_AUTHORIZATION_SIGNING_KEY must be base64 for 32 bytes".to_string()
        })?;
        Ok(())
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

use std::env;
use std::net::SocketAddr;
use std::str::FromStr;

use toph_persistence::SurrealConfig;

pub const DEV_GAME_TICKET_KEY: &str = "dev-game-ticket-signing-key-change-me-please";

#[derive(Debug, Clone)]
pub struct GameConfig {
    /// Public HTTP listener used by health checks and the `/ws` proxy.
    pub bind_addr: String,
    /// Internal Lightyear WebSocket server listener.
    pub ws_bind_addr: String,
    pub surreal: SurrealConfig,
    pub game_ticket_signing_key: String,
    pub server_id: String,
    pub world_id: String,
    pub tick_rate_hz: u32,
    pub persist_every_ticks: u64,
}

impl GameConfig {
    pub fn from_env() -> Result<Self, String> {
        let endpoint = env_or("SURREALDB_ENDPOINT", "memory");
        let is_memory = endpoint == "memory" || endpoint == "mem://";
        let tick_rate_hz = env_or("TICK_RATE_HZ", "60")
            .parse::<u32>()
            .map_err(|_| "TICK_RATE_HZ must be a positive integer".to_string())?
            .clamp(60, 120);
        let config = Self {
            bind_addr: parse_addr("TOPH_BIND_ADDR", "0.0.0.0:8081")?,
            ws_bind_addr: parse_addr("GAME_WS_BIND_ADDR", "127.0.0.1:8085")?,
            surreal: SurrealConfig {
                endpoint,
                namespace: env_or("SURREALDB_NAMESPACE", "toph"),
                database: env_or("SURREALDB_DATABASE", "toph"),
                username: env_opt("SURREALDB_USERNAME")
                    .or_else(|| (!is_memory).then(|| "root".into())),
                password: env_opt("SURREALDB_PASSWORD")
                    .or_else(|| (!is_memory).then(|| "root".into())),
            },
            game_ticket_signing_key: env_or("GAME_TICKET_SIGNING_KEY", DEV_GAME_TICKET_KEY),
            server_id: env_or("GAME_SERVER_ID", "toph-alpha"),
            world_id: env_or("WORLD_ID", "solmar"),
            tick_rate_hz,
            persist_every_ticks: env_or("PERSIST_EVERY_TICKS", "60")
                .parse::<u64>()
                .unwrap_or(60)
                .max(1),
        };
        if config.game_ticket_signing_key.len() < 32
            && env_or("TOPH_ENVIRONMENT", "development") == "production"
        {
            return Err("GAME_TICKET_SIGNING_KEY must be a strong value in production".into());
        }
        Ok(config)
    }

    pub fn test(surreal: SurrealConfig, bind_port: u16, ws_port: u16) -> Self {
        Self {
            bind_addr: format!("127.0.0.1:{bind_port}"),
            ws_bind_addr: format!("127.0.0.1:{ws_port}"),
            surreal,
            game_ticket_signing_key: DEV_GAME_TICKET_KEY.into(),
            server_id: "toph-alpha".into(),
            world_id: "solmar".into(),
            tick_rate_hz: 60,
            persist_every_ticks: 60,
        }
    }
}

fn parse_addr(key: &str, default: &str) -> Result<String, String> {
    let value = env_or(key, default);
    SocketAddr::from_str(&value)
        .map(|addr| addr.to_string())
        .map_err(|_| format!("{key} must be a valid socket address"))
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

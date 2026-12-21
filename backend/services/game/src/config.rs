use std::env;

use toph_persistence::SurrealConfig;

pub const DEV_GAME_TICKET_KEY: &str = "dev-game-ticket-signing-key-change-me-please";

#[derive(Debug, Clone)]
pub struct GameConfig {
    pub bind_addr: String,
    pub surreal: SurrealConfig,
    pub game_ticket_signing_key: String,
    pub server_id: String,
    pub world_id: String,
    pub tick_rate_hz: u32,
    pub world_half_width: f32,
    pub world_half_height: f32,
    pub view_radius: f32,
    pub persist_every_ticks: u64,
}

impl GameConfig {
    pub fn from_env() -> Result<Self, String> {
        let endpoint = env_or("SURREALDB_ENDPOINT", "memory");
        let is_memory = endpoint == "memory" || endpoint == "mem://";
        let tick_rate_hz = env_or("TICK_RATE_HZ", "20")
            .parse::<u32>()
            .map_err(|_| "TICK_RATE_HZ must be a positive integer".to_string())?
            .clamp(1, 60);
        let config = Self {
            bind_addr: env_or("TOPH_BIND_ADDR", "0.0.0.0:8081"),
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
            world_half_width: env_or("WORLD_HALF_WIDTH", "5400")
                .parse::<f32>()
                .unwrap_or(5400.0)
                .max(1.0),
            world_half_height: env_or("WORLD_HALF_HEIGHT", "3000")
                .parse::<f32>()
                .unwrap_or(3000.0)
                .max(1.0),
            view_radius: env_or("VIEW_RADIUS", "64")
                .parse::<f32>()
                .unwrap_or(64.0)
                .max(1.0),
            persist_every_ticks: env_or("PERSIST_EVERY_TICKS", "20")
                .parse::<u64>()
                .unwrap_or(20)
                .max(1),
        };
        if config.game_ticket_signing_key.len() < 32
            && env_or("TOPH_ENVIRONMENT", "development") == "production"
        {
            return Err("GAME_TICKET_SIGNING_KEY must be a strong value in production".into());
        }
        Ok(config)
    }

    pub fn test(store_endpoint: SurrealConfig) -> Self {
        Self {
            bind_addr: "127.0.0.1:0".into(),
            surreal: store_endpoint,
            game_ticket_signing_key: DEV_GAME_TICKET_KEY.into(),
            server_id: "toph-alpha".into(),
            world_id: "solmar".into(),
            tick_rate_hz: 20,
            world_half_width: 5400.0,
            world_half_height: 3000.0,
            view_radius: 64.0,
            persist_every_ticks: 2,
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

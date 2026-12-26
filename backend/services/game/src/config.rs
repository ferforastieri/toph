use lightyear::webtransport::prelude::Identity;
use std::env;
use std::net::SocketAddr;
use std::str::FromStr;
use std::sync::{Arc, atomic::AtomicBool};

use toph_persistence::SurrealConfig;
use toph_simulation::TICK_HZ;

pub const DEV_GAME_TICKET_KEY: &str = "dev-game-ticket-signing-key-change-me-please";

#[derive(Clone)]
pub struct GameConfig {
    /// HTTP listener for service health only.
    pub bind_addr: String,
    /// QUIC listener and certificate for gameplay.
    pub transport_addr: SocketAddr,
    pub identity: Arc<Identity>,
    pub ready: Arc<AtomicBool>,
    pub surreal: SurrealConfig,
    pub game_ticket_signing_key: String,
    pub server_id: String,
    pub routes: toph_protocol::play::RealmRoutes,
    pub primary_url: String,
    pub worker_url: String,
    pub worker_id: String,
    pub journal: Option<std::path::PathBuf>,
    pub world_id: String,
    pub tick_rate_hz: u32,
    pub persist_every_ticks: u64,
}

impl GameConfig {
    pub async fn from_env() -> Result<Self, String> {
        let endpoint = env_or("SURREALDB_ENDPOINT", "memory");
        let is_memory = endpoint == "memory" || endpoint == "mem://";
        if is_memory && env_or("TOPH_ENVIRONMENT", "development").eq_ignore_ascii_case("production")
        {
            return Err("SURREALDB_ENDPOINT must point to a SurrealDB server in production".into());
        }
        let tick_rate_hz = parse_tick_rate(env_opt("TICK_RATE_HZ").as_deref())?;
        let certificate = env_opt("GAME_TLS_CERT").ok_or("GAME_TLS_CERT is required")?;
        let key = env_opt("GAME_TLS_KEY").ok_or("GAME_TLS_KEY is required")?;
        let identity = Identity::load_pemfiles(certificate, key)
            .await
            .map_err(|e| format!("cannot load WebTransport identity: {e}"))?;
        if identity.certificate_chain().as_ref().is_empty() {
            return Err("empty certificate chain".into());
        }
        let production =
            env_or("TOPH_ENVIRONMENT", "development").eq_ignore_ascii_case("production");
        let routes =
            toph_protocol::play::RealmRoutes::parse(&env_or("GAME_REALM_ROUTES", ""), production)?;
        let primary_url = env_or("GAME_SERVER_LOGIN_ENDPOINT", "https://127.0.0.1:4433");
        let worker_url = env_or("GAME_WORKER_URL", &primary_url);
        if (routes.configured()
            && (!toph_protocol::play::valid_endpoint(&primary_url, production) || is_memory))
            || (primary_url != worker_url && !routes.has_worker(&worker_url))
        {
            return Err(
                "realm routing requires a shared database and a configured worker URL".into(),
            );
        }
        let journal = env_opt("GAME_JOURNAL_DIR").map(std::path::PathBuf::from);
        if (production || routes.configured()) && journal.is_none() {
            return Err("GAME_JOURNAL_DIR is required for persistent recovery".into());
        }
        let config = Self {
            routes,
            primary_url,
            worker_url,
            journal,
            worker_id: uuid::Uuid::new_v4().to_string(),
            bind_addr: parse_addr("TOPH_BIND_ADDR", "0.0.0.0:8081")?,
            transport_addr: env_or("GAME_TRANSPORT_ADDR", "127.0.0.1:4433")
                .parse()
                .map_err(|_| "invalid GAME_TRANSPORT_ADDR")?,
            identity: Arc::new(identity),
            ready: Arc::default(),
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
                .clamp(1, 3 * u64::from(TICK_HZ)),
        };
        if (config.game_ticket_signing_key.len() < 32
            || config.game_ticket_signing_key == DEV_GAME_TICKET_KEY)
            && env_or("TOPH_ENVIRONMENT", "development").eq_ignore_ascii_case("production")
        {
            return Err("GAME_TICKET_SIGNING_KEY must be a strong value in production".into());
        }
        Ok(config)
    }

    pub fn test(surreal: SurrealConfig, bind_port: u16, udp_port: u16, identity: Identity) -> Self {
        Self {
            bind_addr: format!("127.0.0.1:{bind_port}"),
            transport_addr: ([127, 0, 0, 1], udp_port).into(),
            identity: Arc::new(identity),
            ready: Arc::default(),
            surreal,
            game_ticket_signing_key: DEV_GAME_TICKET_KEY.into(),
            server_id: "toph-alpha".into(),
            routes: Default::default(),
            primary_url: String::new(),
            worker_url: String::new(),
            journal: None,
            worker_id: uuid::Uuid::new_v4().to_string(),
            world_id: "solmar".into(),
            tick_rate_hz: TICK_HZ,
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

// Prediction and movement use a fixed delta. A server-only override changes
// movement speed and combat timing, so reject mismatched configuration.
fn parse_tick_rate(value: Option<&str>) -> Result<u32, String> {
    if value.is_some_and(|v| v.parse::<u32>().ok() != Some(TICK_HZ)) {
        return Err(format!(
            "TICK_RATE_HZ must match the shared simulation ({TICK_HZ})"
        ));
    }
    Ok(TICK_HZ)
}

#[cfg(test)]
mod tick_tests {
    use super::*;
    #[test]
    fn server_cannot_override_the_prediction_rate() {
        assert_eq!(parse_tick_rate(None), Ok(TICK_HZ));
        assert_eq!(parse_tick_rate(Some("60")), Ok(TICK_HZ));
        for value in ["20", "120", "invalid"] {
            assert!(parse_tick_rate(Some(value)).is_err());
        }
    }
}

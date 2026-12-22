use std::sync::Arc;

use anyhow::Context;
use tokio::net::TcpListener;
use toph_game::config::GameConfig;
use toph_game::runner::SimulationHandle;
use toph_game::state::GameState;
use toph_game::{build_app, spawn_persistence_worker};
use toph_persistence::Store;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();
    let config = GameConfig::from_env().map_err(|message| anyhow::anyhow!(message))?;
    let store = Store::connect(&config.surreal)
        .await
        .context("failed to connect to SurrealDB")?;
    store
        .apply_schema()
        .await
        .context("failed to apply SurrealDB schema")?;
    let (persistence_tx, persistence_rx) = tokio::sync::mpsc::unbounded_channel();
    spawn_persistence_worker(store.clone(), persistence_rx);
    let simulation = SimulationHandle::spawn(&config, persistence_tx);
    let state = GameState::new(Arc::new(config.clone()), store, simulation).await?;
    let app = build_app(state);
    let listener = TcpListener::bind(&config.bind_addr)
        .await
        .with_context(|| format!("failed to bind {}", config.bind_addr))?;
    tracing::info!(address = %config.bind_addr, server_id = %config.server_id, world_id = %config.world_id, "toph-game listening");
    axum::serve(listener, app).await?;
    Ok(())
}

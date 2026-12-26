use std::sync::Arc;

use anyhow::Context;
use tokio::net::TcpListener;
use toph_game::config::GameConfig;
use toph_game::game::build_app;
use toph_game::http;
use toph_game::persist::spawn_persistence_worker;
use toph_persistence::Store;
use tracing_subscriber::EnvFilter;

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .context("failed to build tokio runtime")?;
    let config = Arc::new(
        runtime
            .block_on(GameConfig::from_env())
            .map_err(anyhow::Error::msg)?,
    );
    let handle = runtime.handle().clone();
    let (store, persistence_tx) = runtime.block_on(async {
        let store = Store::connect(&config.surreal)
            .await
            .context("failed to connect to SurrealDB")?;
        store
            .apply_schema()
            .await
            .context("failed to apply SurrealDB schema")?;
        let (persistence_tx, persistence_rx) = tokio::sync::mpsc::channel(32);
        let _worker = spawn_persistence_worker(store.clone(), persistence_rx, &config).await?;
        let listener = TcpListener::bind(&config.bind_addr)
            .await
            .with_context(|| format!("failed to bind {}", config.bind_addr))?;
        let router = http::router(store.clone(), config.ready.clone());
        let address = listener.local_addr()?;
        handle.spawn(async move {
            if let Err(error) = axum::serve(listener, router).await {
                tracing::error!(%error, "toph-game http server stopped");
            }
        });
        tracing::info!(%address, "toph-game http listening");
        Ok::<_, anyhow::Error>((store, persistence_tx))
    })?;
    let mut app = build_app(config, store, persistence_tx, handle).map_err(anyhow::Error::msg)?;
    app.run();
    Ok(())
}

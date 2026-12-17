use anyhow::Context;
use tokio::net::TcpListener;
use toph_download::config::DownloadConfig;
use toph_download::{DownloadState, build_app};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();
    let config = DownloadConfig::from_env().map_err(|message| anyhow::anyhow!(message))?;
    let bind_addr = config.bind_addr.clone();
    let state = DownloadState::new(config);
    let app = build_app(state);
    let listener = TcpListener::bind(&bind_addr)
        .await
        .with_context(|| format!("failed to bind {bind_addr}"))?;
    tracing::info!(address = %bind_addr, "toph-download listening");
    axum::serve(listener, app).await?;
    Ok(())
}

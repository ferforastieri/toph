use std::io::Read;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, bail};
use tokio::net::TcpListener;
use toph_api::config::Config;
use toph_api::state::AppState;
use toph_api::{build_app, now_rfc3339};
use toph_domain::{
    Account, AccountRole, normalize_user_name, validate_password, validate_user_name,
};
use toph_persistence::Store;
use toph_security::hash_password;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let config = Config::from_env().map_err(|message| anyhow::anyhow!(message))?;
    let store = Store::connect(&config.surreal)
        .await
        .context("failed to connect to SurrealDB")?;
    store
        .apply_schema()
        .await
        .context("failed to apply SurrealDB schema")?;

    match args.as_slice() {
        [] => run_server(config, store).await?,
        [command] if command == "serve" => run_server(config, store).await?,
        [command, action, user_name] if command == "admin" && action == "provision" => {
            let user_name = user_name.trim();
            if !validate_user_name(user_name) {
                bail!("invalid_account_name");
            }
            let mut password = String::new();
            std::io::stdin()
                .read_to_string(&mut password)
                .context("failed to read administrator password from stdin")?;
            let password = password.trim_end_matches(['\r', '\n']);
            if !validate_password(password) {
                bail!("administrator password must contain at least 10 characters");
            }
            let password_hash = hash_password(password).map_err(|error| anyhow::anyhow!(error))?;
            let account = Account::new(new_account_id(), user_name, password_hash, now_rfc3339());
            if !store.create_account(&account).await? {
                bail!("account_name_unavailable");
            }
            let promoted = store
                .set_account_role(account.account_id, AccountRole::Administrator)
                .await?
                .ok_or_else(|| anyhow::anyhow!("account_not_found"))?;
            println!("administrator={}", promoted.user_name);
        }
        [command, action, user_name] if command == "admin" && action == "promote" => {
            let normalized = normalize_user_name(user_name);
            let account = store
                .find_account_by_normalized_name(&normalized)
                .await?
                .ok_or_else(|| anyhow::anyhow!("account_not_found"))?;
            let promoted = store
                .set_account_role(account.account_id, AccountRole::Administrator)
                .await?
                .ok_or_else(|| anyhow::anyhow!("account_not_found"))?;
            println!("administrator={}", promoted.user_name);
        }
        _ => {
            eprintln!("usage: toph-api [serve | admin provision <user> | admin promote <user>]");
            std::process::exit(2);
        }
    }
    Ok(())
}

async fn run_server(config: Config, store: Store) -> anyhow::Result<()> {
    spawn_character_deletion_worker(store.clone());
    let state = AppState::new(store, config.clone());
    let app = build_app(state);
    let listener = TcpListener::bind(&config.bind_addr)
        .await
        .with_context(|| format!("failed to bind {}", config.bind_addr))?;
    tracing::info!(address = %config.bind_addr, "toph-api listening");
    axum::serve(listener, app).await?;
    Ok(())
}

fn new_account_id() -> i64 {
    let bytes = *uuid::Uuid::new_v4().as_bytes();
    let mut raw = [0_u8; 8];
    raw.copy_from_slice(&bytes[..8]);
    let value = i64::from_le_bytes(raw) & i64::MAX;
    if value == 0 { 1 } else { value }
}

fn spawn_character_deletion_worker(store: Store) {
    let store = Arc::new(store);
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(300));
        loop {
            interval.tick().await;
            match store.delete_expired_characters(&now_rfc3339()).await {
                Ok(count) if count > 0 => {
                    tracing::info!(count, "deleted expired characters");
                }
                Ok(_) => {}
                Err(error) => {
                    tracing::warn!(%error, "failed to delete expired characters");
                }
            }
        }
    });
}

use std::sync::Arc;

use chrono::{SecondsFormat, Utc};
use toph_persistence::{Store, StoreError};

use crate::config::GameConfig;
use crate::runner::SimulationHandle;

#[derive(Clone)]
pub struct GameState {
    pub config: Arc<GameConfig>,
    pub store: Store,
    pub simulation: SimulationHandle,
}

impl GameState {
    pub async fn new(
        config: Arc<GameConfig>,
        store: Store,
        simulation: SimulationHandle,
    ) -> Result<Self, StoreError> {
        refresh_profiles(&store, &simulation).await?;
        let db = store.clone();
        let updates = simulation.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(std::time::Duration::from_secs(5)).await;
                if let Err(error) = refresh_profiles(&db, &updates).await {
                    tracing::warn!(%error, "keeping last known class profiles");
                }
            }
        });
        Ok(Self {
            config,
            store,
            simulation,
        })
    }
}

async fn refresh_profiles(store: &Store, simulation: &SimulationHandle) -> Result<(), StoreError> {
    let mut profiles = std::collections::HashMap::new();
    for item in store.balances().await? {
        let stats = serde_json::from_str::<toph_protocol::balance::Stats>(&item.payload)
            .ok()
            .filter(|s| s.valid())
            .ok_or_else(|| StoreError::Database(format!("invalid profile: {}", item.archetype)))?;
        profiles.insert(item.archetype, stats);
    }
    simulation.profiles(profiles);
    Ok(())
}
pub fn now_rfc3339() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true)
}

pub async fn authenticate_account(
    state: &GameState,
    account_id: i64,
) -> Result<
    Option<(
        toph_persistence::AccountRecord,
        Vec<toph_persistence::CharacterRecord>,
    )>,
    StoreError,
> {
    let Some(account) = state.store.find_account_by_id(account_id).await? else {
        return Ok(None);
    };
    if !account.is_active() {
        return Ok(None);
    }
    let characters = state
        .store
        .list_characters_by_account(account_id)
        .await?
        .into_iter()
        .filter(|character| character.deletion_scheduled_at.is_none())
        .collect();
    Ok(Some((account, characters)))
}

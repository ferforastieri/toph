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
    pub fn new(config: Arc<GameConfig>, store: Store, simulation: SimulationHandle) -> Self {
        Self {
            config,
            store,
            simulation,
        }
    }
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

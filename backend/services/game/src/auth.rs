use std::sync::Arc;

use bevy::prelude::Entity;
use chrono::{DateTime, SecondsFormat};
use toph_game_data::balance::Stats;
use toph_game_protocol::AuthRequest;
use toph_persistence::Store;
use toph_persistence::models::Progress;
use toph_security::verify_game_ticket;
use toph_simulation::{PLAYER_RADIUS, Position, WorldMap};

use crate::config::GameConfig;
use crate::persist::{now_rfc3339, scoped};

#[derive(Clone, Debug)]
pub struct LoadedCharacter {
    pub lease: String,
    pub leased_at: std::time::Instant,
    pub account_id: i64,
    pub realm: String,
    pub character_id: String,
    pub name: String,
    pub archetype: String,
    pub progress: Progress,
    pub charm: bool,
    pub clan: String,
    pub position: Position,
    pub stats: Stats,
}

pub struct AuthOutcome {
    pub client: Entity,
    pub result: Result<LoadedCharacter, String>,
}

/// Validates the single-use game ticket, character ownership, maintenance and
/// loads the persisted state from the shared SurrealDB.
pub async fn load_character(
    store: &Store,
    config: &Arc<GameConfig>,
    world: &WorldMap,
    request: &AuthRequest,
) -> Result<LoadedCharacter, String> {
    let claims = verify_game_ticket(&config.game_ticket_signing_key, &request.ticket)
        .map_err(|_| "invalid_game_ticket".to_string())?;

    if config
        .routes
        .endpoint(&claims.server_id, &config.primary_url)
        != config.worker_url
    {
        return Err("server_unavailable".into());
    }
    let server_allowed = claims.server_id == config.server_id
        || store.realms().await.is_ok_and(|realms| {
            realms
                .iter()
                .any(|realm| realm.server_id == claims.server_id)
        });
    if !server_allowed {
        return Err("invalid_game_ticket".into());
    }

    let account_id = claims
        .sub
        .parse::<i64>()
        .map_err(|_| "invalid_game_ticket".to_string())?;

    let account = store
        .find_account_by_id(account_id)
        .await
        .map_err(|_| "internal_error".to_string())?
        .ok_or_else(|| "account_unavailable".to_string())?;
    if !account.is_active() {
        return Err("account_unavailable".into());
    }

    let character = store
        .find_character_for_account(account_id, &request.character_id)
        .await
        .map_err(|_| "internal_error".to_string())?
        .ok_or_else(|| "character_not_found".to_string())?;
    if character.deletion_scheduled_at.is_some() {
        return Err("character_pending_deletion".into());
    }

    let maintenance = store
        .get_maintenance(&claims.server_id)
        .await
        .map_err(|_| "internal_error".to_string())?;
    if maintenance.is_some_and(|record| record.enabled) {
        return Err("server_unavailable".into());
    }

    let expires_at = DateTime::from_timestamp(claims.exp, 0)
        .map(|dt| dt.to_rfc3339_opts(SecondsFormat::Secs, true))
        .unwrap_or_else(|| "1970-01-01T00:00:00Z".into());
    let consumed = store
        .consume_ticket(&claims.jti, &expires_at, &now_rfc3339())
        .await
        .map_err(|_| "internal_error".to_string())?;
    if !consumed {
        return Err("ticket_already_used".into());
    }

    let lease = uuid::Uuid::new_v4().to_string();
    let leased_at = std::time::Instant::now();
    let acquired = store
        .claim_character(account_id, &request.character_id, &lease, &config.worker_id)
        .await
        .map_err(|_| "server_unavailable".to_string())?;
    if !acquired {
        return Err("already_playing".into());
    }
    let result = async {
        // Re-read after ownership changes. An earlier owner may have just logged out.
        let character = store
            .find_character_for_account(account_id, &request.character_id)
            .await
            .map_err(|_| "internal_error".to_string())?
            .ok_or_else(|| "character_not_found".to_string())?;
        if character.deletion_scheduled_at.is_some() {
            return Err("character_pending_deletion".into());
        }
        let realm = if claims.server_id == config.server_id {
            String::new()
        } else {
            claims.server_id.clone()
        };
        let saved_position = store
            .load_character_position(&scoped(&realm, &character.character_id))
            .await
            .map_err(|_| "internal_error".to_string())?;
        let position = match saved_position {
            Some(saved) if saved.world_id == config.world_id => {
                let mut pos = Position::new(saved.x as f32, saved.y as f32);
                if character.level >= i64::from(toph_simulation::FLIGHT_LEVEL)
                    && saved.altitude.is_finite()
                {
                    pos.altitude = (saved.altitude as f32).clamp(0., toph_simulation::MAX_ALTITUDE);
                    pos.mounted = pos.altitude > 0.;
                }
                if pos.x.is_finite() && pos.z.is_finite() {
                    pos
                } else {
                    world.spawn()
                }
            }
            _ => world.spawn(),
        };
        let position = world.resolve_collision(position, PLAYER_RADIUS);

        if toph_game_data::skills::starter(&character.archetype).is_none() {
            return Err("invalid_class".into());
        }
        let stats = store
            .balances()
            .await
            .ok()
            .and_then(|balances| {
                balances
                    .into_iter()
                    .find(|item| item.archetype == character.archetype)
                    .and_then(|item| serde_json::from_str::<Stats>(&item.payload).ok())
                    .filter(Stats::valid)
            })
            .unwrap_or_else(|| Stats::initial(&character.archetype));

        let wallet = store
            .wallet(&character.character_id)
            .await
            .map_err(|_| "internal_error".to_string())?;
        Ok(LoadedCharacter {
            lease: lease.clone(),
            leased_at,
            charm: wallet.charm,
            clan: wallet.clan,
            account_id,
            realm,
            character_id: character.character_id,
            name: character.name,
            archetype: character.archetype,
            progress: Progress {
                level: character.level,
                hp_percent: character.hp_percent,
                mana_percent: character.mana_percent,
                xp: character.xp,
                crystals: character.crystals,
                potions: character.potions,
            },
            position,
            stats,
        })
    }
    .await;
    if result.is_err() {
        let _ = store.release_character(&request.character_id, &lease).await;
    }
    result
}

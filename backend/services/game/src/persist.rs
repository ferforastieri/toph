mod journal;
use journal::Journal;
use std::collections::HashMap;
use std::time::Duration;
use tokio::time::timeout;

const WRITE_TIMEOUT: Duration = Duration::from_secs(2);

use serde_json::json;
use tokio::sync::{mpsc as tokio_mpsc, oneshot};
use toph_persistence::Store;
use toph_persistence::models::Progress;

#[derive(Debug, Clone)]
pub struct PersistPlayer {
    pub lease: String,
    pub logout: bool,
    pub character_id: String,
    pub x: f32,
    pub z: f32,
    pub altitude: f32,
}

#[derive(Debug)]
pub struct PersistSnapshot {
    pub changes: HashMap<String, Progress>,
    pub confirmed: oneshot::Sender<Vec<String>>,
    pub realm: String,
    pub world_id: String,
    pub tick: u64,
    pub players: Vec<PersistPlayer>,
}

pub async fn spawn_persistence_worker(
    store: Store,
    mut rx: tokio_mpsc::Receiver<PersistSnapshot>,
    config: &crate::config::GameConfig,
) -> anyhow::Result<tokio::task::JoinHandle<()>> {
    let mut journal = match &config.journal {
        Some(dir) => Some(Journal::open(dir, &config.worker_id, &store).await?),
        None => None,
    };
    Ok(tokio::spawn(async move {
        while let Some(snapshot) = rx.recv().await {
            persist_snapshot(&store, snapshot, journal.as_mut()).await;
        }
    }))
}

pub fn scoped(realm: &str, key: &str) -> String {
    if realm.is_empty() {
        key.to_owned()
    } else {
        format!("{realm}:{key}")
    }
}

pub fn now_rfc3339() -> String {
    use chrono::{SecondsFormat, Utc};
    Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true)
}

async fn persist_snapshot(
    store: &Store,
    snapshot: PersistSnapshot,
    mut journal: Option<&mut Journal>,
) {
    let mut failed = Vec::new();
    let mut changes = snapshot.changes;
    let mut batch = Vec::new();
    let updated_at = now_rfc3339();
    let mut positions = Vec::with_capacity(snapshot.players.len());
    for player in &snapshot.players {
        positions.push(json!({
            "characterId": player.character_id,
            "x": player.x,
            "z": player.z,
            "altitude":player.altitude,
        }));
        // The existing position table stores the two horizontal coordinates
        // as `x` and `y`; `y` now carries the world Z coordinate.
        let Some(progress) = changes.remove(&player.character_id) else {
            failed.push(player.character_id.clone());
            continue;
        };
        batch.push(toph_persistence::models::PlayerCheckpoint {
            sequence: (snapshot.tick * 2) as i64,
            actor: player.character_id.clone(),
            lease: player.lease.clone(),
            logout: player.logout,
            progress,
            location: toph_persistence::models::CharacterPositionRecord {
                character_id: scoped(&snapshot.realm, &player.character_id),
                world_id: snapshot.world_id.clone(),
                x: f64::from(player.x),
                y: f64::from(player.z),
                altitude: f64::from(player.altitude),
                updated_at: updated_at.clone(),
            },
        });
    }
    failed.extend(changes.into_keys());
    if let Some(log) = journal.as_mut()
        && let Err(error) = log.record(&batch, true).await
    {
        tracing::error!(%error, "cannot stage game journal");
        failed.extend(batch.into_iter().map(|row| row.actor));
        let _ = snapshot.confirmed.send(failed);
        return;
    }
    for chunk in batch.chunks(32) {
        if let result @ (Err(_) | Ok(Err(_))) =
            timeout(WRITE_TIMEOUT, store.save_checkpoints(chunk.to_vec())).await
        {
            tracing::warn!(?result, "failed to persist checkpoint batch");
            failed.extend(chunk.iter().map(|row| row.actor.clone()));
        }
    }
    if let Some(log) = journal {
        let errors: std::collections::HashSet<_> = failed.iter().cloned().collect();
        batch.retain(|row| !errors.contains(&row.actor));
        if !batch.is_empty()
            && let Err(error) = log.record(&batch, false).await
        {
            tracing::error!(%error,"game journal retirement failed");
            failed.extend(batch.into_iter().map(|row| row.actor));
        }
    }
    if !failed.is_empty() {
        let _ = snapshot.confirmed.send(failed);
        return;
    }
    let positions_json = serde_json::to_string(&positions).unwrap_or_else(|_| "[]".into());
    let _ = snapshot.confirmed.send(failed);
    if let result @ (Err(_) | Ok(Err(_))) = timeout(
        WRITE_TIMEOUT,
        store.save_world_snapshot(
            &scoped(&snapshot.realm, &snapshot.world_id),
            snapshot.tick as i64,
            &positions_json,
            &updated_at,
        ),
    )
    .await
    {
        tracing::warn!(?result, "failed to persist world snapshot");
    }
}

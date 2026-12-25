use std::collections::HashMap;

use serde_json::json;
use tokio::sync::{mpsc as tokio_mpsc, oneshot};
use toph_persistence::Store;
use toph_persistence::models::Progress;

#[derive(Debug, Clone)]
pub struct PersistPlayer {
    pub character_id: String,
    pub x: f32,
    pub z: f32,
}

#[derive(Debug)]
pub struct PersistSnapshot {
    pub changes: HashMap<String, Progress>,
    pub confirmed: Option<oneshot::Sender<Vec<String>>>,
    pub realm: String,
    pub world_id: String,
    pub tick: u64,
    pub players: Vec<PersistPlayer>,
}

pub fn spawn_persistence_worker(
    store: Store,
    mut rx: tokio_mpsc::UnboundedReceiver<PersistSnapshot>,
) {
    tokio::spawn(async move {
        while let Some(snapshot) = rx.recv().await {
            persist_snapshot(&store, snapshot).await;
        }
    });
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

async fn persist_snapshot(store: &Store, snapshot: PersistSnapshot) {
    let mut failed = Vec::new();
    for (id, progress) in snapshot.changes {
        if let Err(error) = store.save_progress(&id, progress).await {
            tracing::warn!(%error, "failed to save player progress");
            failed.push(id);
        }
    }
    if let Some(confirmed) = snapshot.confirmed {
        let _ = confirmed.send(failed);
    }
    if snapshot.players.is_empty() {
        return;
    }
    let updated_at = now_rfc3339();
    let mut positions = Vec::with_capacity(snapshot.players.len());
    for player in &snapshot.players {
        positions.push(json!({
            "characterId": player.character_id,
            "x": player.x,
            "z": player.z,
        }));
        // The existing position table stores the two horizontal coordinates
        // as `x` and `y`; `y` now carries the world Z coordinate.
        if let Err(error) = store
            .save_character_position(
                &scoped(&snapshot.realm, &player.character_id),
                &snapshot.world_id,
                f64::from(player.x),
                f64::from(player.z),
                &updated_at,
            )
            .await
        {
            tracing::warn!(%error, "failed to persist character position");
        }
    }
    let positions_json = serde_json::to_string(&positions).unwrap_or_else(|_| "[]".into());
    if let Err(error) = store
        .save_world_snapshot(
            &scoped(&snapshot.realm, &snapshot.world_id),
            snapshot.tick as i64,
            &positions_json,
            &updated_at,
        )
        .await
    {
        tracing::warn!(%error, "failed to persist world snapshot");
    }
}

//! A single locked file set per game process. Only the persistence task writes
//! it. Never acknowledge a database write until its local record is retired.
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use toph_persistence::{Store, models::PlayerCheckpoint};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Pending {
    worker: String,
    by_lease: BTreeMap<String, PlayerCheckpoint>,
}

pub(super) struct Journal {
    _lock: File,
    dir: PathBuf,
    state: Pending,
}

impl Journal {
    pub(super) async fn open(path: &Path, worker: &str, store: &Store) -> Result<Self> {
        fs::create_dir_all(path)?;
        let lock = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path.join("worker.lock"))?;
        lock.try_lock()
            .context("another process owns this game journal")?;
        let dir = path.to_owned();
        let file = dir.join("pending.json");
        match fs::read(&file) {
            Ok(bytes) => {
                let prior: Pending = serde_json::from_slice(&bytes)
                    .context("invalid game journal, refusing to discard progress")?;
                ensure!(!prior.worker.is_empty(), "missing journal owner");
                let mut rows = Vec::new();
                for (token, mut row) in prior.by_lease {
                    ensure!(
                        !token.is_empty() && token == row.lease,
                        "invalid checkpoint lease"
                    );
                    row.logout = true;
                    rows.push(row);
                }
                // An interrupted replay is safe. A newer owner or a later market
                // transaction always wins in the database.
                for chunk in rows.chunks(32) {
                    store.save_checkpoints(chunk.to_vec()).await?;
                }
                store.release_worker(&prior.worker).await?;
                tracing::info!(checkpoints = rows.len(), "recovered game journal");
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(e.into()),
        }
        let journal = Self {
            _lock: lock,
            dir,
            state: Pending {
                worker: worker.into(),
                by_lease: BTreeMap::new(),
            },
        };
        journal.write()?;
        Ok(journal)
    }

    fn write(&self) -> Result<()> {
        let staging = self.dir.join("pending.tmp");
        let mut options = File::options();
        options.write(true).truncate(true).create(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(&staging)?;
        file.write_all(&serde_json::to_vec(&self.state)?)?;
        file.sync_all()?;
        drop(file);
        fs::rename(staging, self.dir.join("pending.json"))?;
        #[cfg(unix)]
        File::open(&self.dir)?.sync_all()?;
        Ok(())
    }

    pub(super) async fn record(&mut self, rows: &[PlayerCheckpoint], pending: bool) -> Result<()> {
        for row in rows {
            if pending {
                self.state.by_lease.insert(row.lease.clone(), row.clone());
            } else {
                self.state.by_lease.remove(&row.lease);
            }
        }
        // Keep fsync off the simulation and async I/O threads.
        tokio::task::block_in_place(|| self.write())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use toph_domain::{Account, Character};
    use toph_persistence::{
        SurrealConfig,
        models::{CharacterPositionRecord, Progress},
    };

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn crash_before_ack_replays_latest_once_and_never_reverts_a_new_owner() {
        let dir = std::env::temp_dir().join(format!("toph-journal-{}", uuid::Uuid::new_v4()));
        let store = Store::connect(&SurrealConfig::memory()).await.unwrap();
        store.apply_schema().await.unwrap();
        let now = crate::persist::now_rfc3339();
        store
            .create_account(&Account::new(41, "Test", "test".into(), now.clone()))
            .await
            .unwrap();
        store
            .create_character(&Character::new(
                "actor".into(),
                41,
                "Reboot",
                "archer",
                "female",
                now.clone(),
            ))
            .await
            .unwrap();
        let mut row = PlayerCheckpoint {
            actor: "actor".into(),
            lease: "first".into(),
            logout: false,
            sequence: 1,
            progress: Progress {
                level: 20,
                hp_percent: 88,
                mana_percent: 77,
                xp: 91,
                crystals: 18,
                potions: 6,
            },
            location: CharacterPositionRecord {
                character_id: "beta:actor".into(),
                world_id: "solmar".into(),
                x: 1.,
                y: 3.,
                altitude: 8.,
                updated_at: now,
            },
        };
        let mut log = Journal::open(&dir, "before", &store).await.unwrap();
        assert!(Journal::open(&dir, "concurrent", &store).await.is_err());
        assert!(
            store
                .claim_character(41, "actor", "first", "before")
                .await
                .unwrap()
        );
        log.record(&[row.clone()], true).await.unwrap();
        row.sequence = 2;
        row.progress.crystals = 42;
        log.record(&[row.clone()], true).await.unwrap();
        drop(log);
        let mut log = Journal::open(&dir, "after", &store).await.unwrap();
        assert_eq!(store.wallet("actor").await.unwrap().crystals, 42);
        assert_eq!(
            store
                .load_character_position("beta:actor")
                .await
                .unwrap()
                .unwrap()
                .altitude,
            8.
        );
        assert!(
            store
                .claim_character(41, "actor", "second", "after")
                .await
                .unwrap()
        );
        row.lease = "second".into();
        row.progress.crystals = 7;
        log.record(&[row.clone()], true).await.unwrap();
        store.release_character("actor", "second").await.unwrap();
        assert!(
            store
                .claim_character(41, "actor", "third", "elsewhere")
                .await
                .unwrap()
        );
        drop(log);
        drop(Journal::open(&dir, "again", &store).await.unwrap());
        assert_eq!(store.wallet("actor").await.unwrap().crystals, 42);
        assert!(
            !store
                .claim_character(41, "actor", "fourth", "again")
                .await
                .unwrap()
        );
        fs::write(dir.join("pending.json"), b"{").unwrap();
        assert!(Journal::open(&dir, "invalid", &store).await.is_err());
        assert_eq!(fs::read(dir.join("pending.json")).unwrap(), b"{");
        fs::remove_dir_all(dir).unwrap();
    }
}

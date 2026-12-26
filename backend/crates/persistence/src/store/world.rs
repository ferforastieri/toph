use super::*;

impl Store {
    pub async fn save_world_snapshot(
        &self,
        world_id: &str,
        tick: i64,
        positions_json: &str,
        updated_at: &str,
    ) -> Result<(), StoreError> {
        let existing = self.load_world_snapshot(world_id).await?;
        if existing.is_some() {
            self.db
                .query(
                    "UPDATE world_snapshot SET tick = $tick, positions_json = $positions_json, \
                     updated_at = $updated_at WHERE world_id = $world_id",
                )
                .bind(("tick", tick))
                .bind(("positions_json", positions_json.to_string()))
                .bind(("updated_at", updated_at.to_string()))
                .bind(("world_id", world_id.to_string()))
                .await
                .map_err(db_error)?
                .check()
                .map_err(db_error)?;
        } else {
            self.db
                .query(
                    "CREATE world_snapshot SET world_id = $world_id, tick = $tick, \
                     positions_json = $positions_json, updated_at = $updated_at",
                )
                .bind(("world_id", world_id.to_string()))
                .bind(("tick", tick))
                .bind(("positions_json", positions_json.to_string()))
                .bind(("updated_at", updated_at.to_string()))
                .await
                .map_err(db_error)?
                .check()
                .map_err(db_error)?;
        }
        Ok(())
    }

    pub async fn load_world_snapshot(
        &self,
        world_id: &str,
    ) -> Result<Option<WorldSnapshotRecord>, StoreError> {
        let mut response = self
            .db
            .query(
                "SELECT world_id, tick, positions_json, updated_at FROM world_snapshot \
                 WHERE world_id = $world_id LIMIT 1",
            )
            .bind(("world_id", world_id.to_string()))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        let mut rows: Vec<WorldSnapshotRecord> = response.take(0).map_err(db_error)?;
        Ok(rows.pop())
    }

    pub async fn save_character_position(
        &self,
        character_id: &str,
        world_id: &str,
        x: f64,
        y: f64,
        updated_at: &str,
    ) -> Result<(), StoreError> {
        self.save_location(character_id, world_id, [x, y, 0.], updated_at)
            .await
    }

    pub async fn save_location(
        &self,
        character_id: &str,
        world_id: &str,
        [x, y, altitude]: [f64; 3],
        updated_at: &str,
    ) -> Result<(), StoreError> {
        let existing = self.load_character_position(character_id).await?;
        if existing.is_some() {
            self.db
                .query(
                    "UPDATE character_position SET world_id = $world_id, x = $x, y = $y, altitude = $altitude, \
                     updated_at = $updated_at WHERE character_id = $character_id",
                )
                .bind(("world_id", world_id.to_string()))
                .bind(("x", x))
                .bind(("y", y)).bind(("altitude",altitude))
                .bind(("updated_at", updated_at.to_string()))
                .bind(("character_id", character_id.to_string()))
                .await
                .map_err(db_error)?
                .check()
                .map_err(db_error)?;
        } else {
            self.db
                .query(
                    "CREATE character_position SET character_id = $character_id, \
                     world_id = $world_id, x = $x, y = $y, altitude = $altitude, updated_at = $updated_at",
                )
                .bind(("character_id", character_id.to_string()))
                .bind(("world_id", world_id.to_string()))
                .bind(("x", x))
                .bind(("y", y)).bind(("altitude",altitude))
                .bind(("updated_at", updated_at.to_string()))
                .await
                .map_err(db_error)?
                .check()
                .map_err(db_error)?;
        }
        Ok(())
    }

    pub async fn load_character_position(
        &self,
        character_id: &str,
    ) -> Result<Option<CharacterPositionRecord>, StoreError> {
        let mut response = self
            .db
            .query(
                "SELECT character_id, world_id, x, y, altitude ?? 0.0f AS altitude, updated_at FROM character_position \
                 WHERE character_id = $character_id LIMIT 1",
            )
            .bind(("character_id", character_id.to_string()))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        let mut rows: Vec<CharacterPositionRecord> = response.take(0).map_err(db_error)?;
        Ok(rows.pop())
    }
}

impl Store {
    /// The location and character progression must be committed together.
    pub async fn save_checkpoints(
        &self,
        rows: Vec<crate::models::PlayerCheckpoint>,
    ) -> Result<(), StoreError> {
        let saved: Option<bool> = self
            .db
            .query(include_str!("checkpoint.surql"))
            .bind(("rows", rows))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?
            .take(0)
            .map_err(db_error)?;
        if saved != Some(true) {
            return Err(StoreError::Database("checkpoint not acknowledged".into()));
        }
        Ok(())
    }
}

#[cfg(test)]
mod checkpoint_tests {
    use super::*;
    use crate::models::{CharacterPositionRecord, PlayerCheckpoint, Progress};
    #[tokio::test]
    async fn failed_batch_never_commits_half_a_character() {
        let store = Store::connect(&SurrealConfig::memory()).await.unwrap();
        store.apply_schema().await.unwrap();
        store.db.query("CREATE character SET character_id='first', normalized_name='one', account_id=7, level=1").await.unwrap().check().unwrap();
        assert!(store.claim_character(7, "first", "a", "one").await.unwrap());
        assert!(!store.claim_character(7, "first", "b", "two").await.unwrap());
        let row = |id: &str| PlayerCheckpoint {
            lease: "a".into(),
            logout: false,
            sequence: 1,
            actor: id.into(),
            progress: Progress {
                xp: 1,
                level: 3,
                hp_percent: 100,
                mana_percent: 50,
                crystals: 5,
                potions: 0,
            },
            location: CharacterPositionRecord {
                character_id: format!("beta:{id}"),
                world_id: "solmar".into(),
                x: 7.,
                y: 3.,
                altitude: 0.,
                updated_at: "test".into(),
            },
        };
        assert!(
            store
                .save_checkpoints(vec![row("first"), row("unknown")])
                .await
                .is_err()
        );
        assert!(
            store
                .load_character_position("beta:first")
                .await
                .unwrap()
                .is_none()
        );
        store.save_checkpoints(vec![row("first")]).await.unwrap();
        assert_eq!(
            store
                .load_character_position("beta:first")
                .await
                .unwrap()
                .unwrap()
                .x,
            7.
        );
        assert_eq!(store.wallet("first").await.unwrap().crystals, 5);
        let mut final_save = row("first");
        final_save.progress.crystals = 23;
        final_save.sequence = 2;
        final_save.logout = true;
        store.save_checkpoints(vec![final_save]).await.unwrap();
        assert!(store.claim_character(7, "first", "b", "two").await.unwrap());
        store.save_checkpoints(vec![row("first")]).await.unwrap();
        store.release_worker("one").await.unwrap();
        assert!(
            !store
                .claim_character(7, "first", "c", "three")
                .await
                .unwrap()
        );
        assert_eq!(store.wallet("first").await.unwrap().crystals, 23);
    }
}

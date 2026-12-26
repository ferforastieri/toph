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
        let existing = self.load_character_position(character_id).await?;
        if existing.is_some() {
            self.db
                .query(
                    "UPDATE character_position SET world_id = $world_id, x = $x, y = $y, \
                     updated_at = $updated_at WHERE character_id = $character_id",
                )
                .bind(("world_id", world_id.to_string()))
                .bind(("x", x))
                .bind(("y", y))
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
                     world_id = $world_id, x = $x, y = $y, updated_at = $updated_at",
                )
                .bind(("character_id", character_id.to_string()))
                .bind(("world_id", world_id.to_string()))
                .bind(("x", x))
                .bind(("y", y))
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
                "SELECT character_id, world_id, x, y, updated_at FROM character_position \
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

use super::*;

impl Store {
    pub async fn create_character(
        &self,
        character: &Character,
    ) -> Result<CharacterCreateOutcome, StoreError> {
        let existing = self
            .list_characters_by_account(character.account_id)
            .await?;
        if existing.len() >= MAX_CHARACTERS_PER_ACCOUNT {
            return Ok(CharacterCreateOutcome::SlotsFull);
        }
        if self
            .find_character_by_normalized_name(&character.normalized_name)
            .await?
            .is_some()
        {
            return Ok(CharacterCreateOutcome::NameUnavailable);
        }
        let response = self
            .db
            .query(
                "CREATE character SET character_id = $character_id, account_id = $account_id, \
                 name = $name, normalized_name = $normalized_name, archetype = $archetype, \
                 gender = $gender, level = $level, created_at = $created_at, \
                 hp_percent = $hp_percent, mana_percent = $mana_percent, \
                 deletion_scheduled_at = $deletion_scheduled_at",
            )
            .bind(("character_id", character.character_id.clone()))
            .bind(("account_id", character.account_id))
            .bind(("name", character.name.clone()))
            .bind(("normalized_name", character.normalized_name.clone()))
            .bind(("archetype", character.archetype.clone()))
            .bind(("gender", character.gender.clone()))
            .bind(("level", character.level))
            .bind(("hp_percent", character.hp_percent))
            .bind(("mana_percent", character.mana_percent))
            .bind(("created_at", character.created_at.clone()))
            .bind((
                "deletion_scheduled_at",
                character.deletion_scheduled_at.clone(),
            ))
            .await
            .map_err(db_error)?;
        match response.check() {
            Ok(_) => Ok(CharacterCreateOutcome::Created),
            Err(error) if is_unique_violation(&error.to_string()) => {
                Ok(CharacterCreateOutcome::NameUnavailable)
            }
            Err(error) => Err(db_error(error)),
        }
    }

    async fn find_character_by_normalized_name(
        &self,
        normalized_name: &str,
    ) -> Result<Option<CharacterRecord>, StoreError> {
        let sql = format!(
            "SELECT {CHARACTER_COLUMNS} FROM character WHERE normalized_name = $name LIMIT 1"
        );
        let mut response = self
            .db
            .query(sql)
            .bind(("name", normalized_name.to_string()))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        let mut rows: Vec<CharacterRecord> = response.take(0).map_err(db_error)?;
        Ok(rows.pop())
    }

    pub async fn list_characters_by_account(
        &self,
        account_id: i64,
    ) -> Result<Vec<CharacterRecord>, StoreError> {
        let sql =
            format!("SELECT {CHARACTER_COLUMNS} FROM character WHERE account_id = $account_id");
        let mut response = self
            .db
            .query(sql)
            .bind(("account_id", account_id))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        let mut rows: Vec<CharacterRecord> = response.take(0).map_err(db_error)?;
        rows.sort_by(|left, right| left.created_at.cmp(&right.created_at));
        Ok(rows)
    }

    pub async fn find_character_for_account(
        &self,
        account_id: i64,
        character_id: &str,
    ) -> Result<Option<CharacterRecord>, StoreError> {
        let sql = format!(
            "SELECT {CHARACTER_COLUMNS} FROM character WHERE account_id = $account_id AND character_id = $character_id LIMIT 1"
        );
        let mut response = self
            .db
            .query(sql)
            .bind(("account_id", account_id))
            .bind(("character_id", character_id.to_string()))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        let mut rows: Vec<CharacterRecord> = response.take(0).map_err(db_error)?;
        Ok(rows.pop())
    }

    pub async fn count_characters(&self) -> Result<i64, StoreError> {
        let mut response = self
            .db
            .query("SELECT character_id FROM character")
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        let rows: Vec<CharacterIdRow> = response.take(0).map_err(db_error)?;
        Ok(rows.len() as i64)
    }

    pub async fn schedule_character_deletion(
        &self,
        account_id: i64,
        character_id: &str,
        when: &str,
    ) -> Result<Option<CharacterRecord>, StoreError> {
        let existing = self
            .find_character_for_account(account_id, character_id)
            .await?;
        if existing.is_none() {
            return Ok(None);
        }
        self.db
            .query(
                "UPDATE character SET deletion_scheduled_at = $when \
                 WHERE account_id = $account_id AND character_id = $character_id",
            )
            .bind(("when", when.to_string()))
            .bind(("account_id", account_id))
            .bind(("character_id", character_id.to_string()))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        self.find_character_for_account(account_id, character_id)
            .await
    }

    pub async fn restore_character(
        &self,
        account_id: i64,
        character_id: &str,
    ) -> Result<Option<CharacterRecord>, StoreError> {
        let existing = self
            .find_character_for_account(account_id, character_id)
            .await?;
        if existing.is_none() {
            return Ok(None);
        }
        self.db
            .query(
                "UPDATE character SET deletion_scheduled_at = NONE \
                 WHERE account_id = $account_id AND character_id = $character_id",
            )
            .bind(("account_id", account_id))
            .bind(("character_id", character_id.to_string()))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        self.find_character_for_account(account_id, character_id)
            .await
    }

    pub async fn delete_expired_characters(&self, now: &str) -> Result<usize, StoreError> {
        let sql = format!("SELECT {CHARACTER_COLUMNS} FROM character");
        let mut response = self
            .db
            .query(sql)
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        let rows: Vec<CharacterRecord> = response.take(0).map_err(db_error)?;
        let expired: Vec<CharacterRecord> = rows
            .into_iter()
            .filter(|character| {
                character
                    .deletion_scheduled_at
                    .as_deref()
                    .is_some_and(|scheduled| scheduled <= now)
            })
            .collect();
        for character in &expired {
            self.db
                .query("DELETE character WHERE character_id = $id")
                .bind(("id", character.character_id.clone()))
                .await
                .map_err(db_error)?
                .check()
                .map_err(db_error)?;
        }
        Ok(expired.len())
    }

    // ---- Sessions & tickets ----

    pub async fn save_progress(
        &self,
        id: &str,
        progress: crate::models::Progress,
    ) -> Result<(), StoreError> {
        self.db
            .query("UPDATE character MERGE $progress WHERE character_id = $character_id")
            .bind(("character_id", id.to_owned()))
            .bind(("progress", progress))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        Ok(())
    }
}

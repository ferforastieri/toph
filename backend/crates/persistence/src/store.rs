use std::fmt::Display;

use surrealdb::Surreal;
use surrealdb::engine::any::{self, Any};
use surrealdb::opt::auth::Root;
use surrealdb::types::SurrealValue;
use thiserror::Error;
use toph_domain::{Account, AccountRole, AccountStatus, Character, MAX_CHARACTERS_PER_ACCOUNT};

use crate::models::{
    AccountIdRow, AccountRecord, AiMemoryRecord, AuditRecord, CharacterCreateOutcome,
    CharacterIdRow, CharacterPositionRecord, CharacterRecord, MaintenanceRecord, NewsRecord,
    SessionRecord, WorldSnapshotRecord,
};

const ACCOUNT_COLUMNS: &str = "account_id, user_name, normalized_user_name, password_hash, role, status, suspension_reason, suspended_at, created_at";
// Characters created before the HUD have no gauges. Preserve explicit zeroes.
const CHARACTER_COLUMNS: &str = "character_id, account_id, name, normalized_name, archetype, gender, level, \
    hp_percent ?? 100 AS hp_percent, mana_percent ?? 100 AS mana_percent, xp ?? 0 AS xp, \
    crystals ?? 0 AS crystals, potions ?? 0 AS potions, created_at, deletion_scheduled_at";
const SESSION_COLUMNS: &str = "token_hash, account_id, kind, expires_at, created_at";
const MEMORY_COLUMNS: &str = "memory_id, entity_id, content, importance, tags, created_at";
const AUDIT_COLUMNS: &str =
    "audit_id, administrator_account_id, action, target, details, created_at";

#[derive(Debug, Clone)]
pub struct SurrealConfig {
    pub endpoint: String,
    pub namespace: String,
    pub database: String,
    pub username: Option<String>,
    pub password: Option<String>,
}

impl SurrealConfig {
    pub fn memory() -> Self {
        Self {
            endpoint: "memory".into(),
            namespace: "toph".into(),
            database: "toph".into(),
            username: None,
            password: None,
        }
    }
}

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("database error: {0}")]
    Database(String),
    #[error("not found")]
    NotFound,
    #[error("conflict: {0}")]
    Conflict(String),
}

fn db_error(error: impl Display) -> StoreError {
    StoreError::Database(error.to_string())
}

fn is_unique_violation(error: &str) -> bool {
    let lower = error.to_ascii_lowercase();
    lower.contains("already contains")
        || lower.contains("duplicate")
        || lower.contains("unique")
        || lower.contains("already exists")
}

#[derive(Clone)]
pub struct Store {
    db: Surreal<Any>,
}

impl Store {
    pub async fn connect(config: &SurrealConfig) -> Result<Self, StoreError> {
        let endpoint = config.endpoint.trim();
        let db = if endpoint == "memory" || endpoint == "mem://" {
            any::connect("memory").await.map_err(db_error)?
        } else {
            let db = any::connect(endpoint.to_string()).await.map_err(db_error)?;
            if let (Some(username), Some(password)) =
                (config.username.clone(), config.password.clone())
            {
                db.signin(Root { username, password })
                    .await
                    .map_err(db_error)?;
            }
            db
        };
        db.use_ns(config.namespace.clone())
            .use_db(config.database.clone())
            .await
            .map_err(db_error)?;
        Ok(Self { db })
    }

    pub async fn health(&self) -> Result<(), StoreError> {
        self.db
            .query("RETURN 1")
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        Ok(())
    }

    pub async fn apply_schema(&self) -> Result<(), StoreError> {
        let sql = r#"
            DEFINE INDEX IF NOT EXISTS account_account_id ON account FIELDS account_id UNIQUE;
            DEFINE INDEX IF NOT EXISTS account_normalized_name ON account FIELDS normalized_user_name UNIQUE;
            DEFINE INDEX IF NOT EXISTS character_character_id ON character FIELDS character_id UNIQUE;
            DEFINE INDEX IF NOT EXISTS character_normalized_name ON character FIELDS normalized_name UNIQUE;
            DEFINE INDEX IF NOT EXISTS character_account_id ON character FIELDS account_id;
            DEFINE INDEX IF NOT EXISTS session_token_hash ON session FIELDS token_hash UNIQUE;
            DEFINE INDEX IF NOT EXISTS session_account_id ON session FIELDS account_id;
            DEFINE INDEX IF NOT EXISTS ticket_use_jti ON ticket_use FIELDS jti UNIQUE;
            DEFINE INDEX IF NOT EXISTS server_state_server_id ON server_state FIELDS server_id UNIQUE;
            DEFINE INDEX IF NOT EXISTS realm_server ON realm FIELDS server_id UNIQUE;
            DEFINE INDEX IF NOT EXISTS realm_name ON realm FIELDS normalized_name UNIQUE;
            DEFINE INDEX IF NOT EXISTS balance_class ON balance FIELDS archetype UNIQUE;
            DEFINE INDEX IF NOT EXISTS world_snapshot_world_id ON world_snapshot FIELDS world_id UNIQUE;
            DEFINE INDEX IF NOT EXISTS character_position_character_id ON character_position FIELDS character_id UNIQUE;
            DEFINE INDEX IF NOT EXISTS ai_memory_entity_id ON ai_memory FIELDS entity_id;
            DEFINE INDEX IF NOT EXISTS audit_audit_id ON audit FIELDS audit_id UNIQUE;
            DEFINE INDEX IF NOT EXISTS news_id_unique ON news FIELDS news_id UNIQUE;
            DEFINE INDEX IF NOT EXISTS news_by_locale ON news FIELDS locale, published_at;
        "#;
        self.db
            .query(sql)
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        Ok(())
    }

    // ---- Accounts ----

    pub async fn create_account(&self, account: &Account) -> Result<bool, StoreError> {
        if self
            .find_account_by_normalized_name(&account.normalized_user_name)
            .await?
            .is_some()
        {
            return Ok(false);
        }
        let response = self
            .db
            .query(
                "CREATE account SET account_id = $account_id, user_name = $user_name, \
                 normalized_user_name = $normalized_user_name, password_hash = $password_hash, \
                 role = $role, status = $status, suspension_reason = $suspension_reason, \
                 suspended_at = $suspended_at, created_at = $created_at",
            )
            .bind(("account_id", account.account_id))
            .bind(("user_name", account.user_name.clone()))
            .bind(("normalized_user_name", account.normalized_user_name.clone()))
            .bind(("password_hash", account.password_hash.clone()))
            .bind(("role", account.role.as_str().to_string()))
            .bind(("status", account.status.as_str().to_string()))
            .bind(("suspension_reason", account.suspension_reason.clone()))
            .bind(("suspended_at", account.suspended_at.clone()))
            .bind(("created_at", account.created_at.clone()))
            .await
            .map_err(db_error)?;
        match response.check() {
            Ok(_) => Ok(true),
            Err(error) if is_unique_violation(&error.to_string()) => Ok(false),
            Err(error) => Err(db_error(error)),
        }
    }

    pub async fn find_account_by_normalized_name(
        &self,
        normalized_user_name: &str,
    ) -> Result<Option<AccountRecord>, StoreError> {
        let sql = format!(
            "SELECT {ACCOUNT_COLUMNS} FROM account WHERE normalized_user_name = $name LIMIT 1"
        );
        let mut response = self
            .db
            .query(sql)
            .bind(("name", normalized_user_name.to_string()))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        let mut rows: Vec<AccountRecord> = response.take(0).map_err(db_error)?;
        Ok(rows.pop())
    }

    pub async fn find_account_by_id(
        &self,
        account_id: i64,
    ) -> Result<Option<AccountRecord>, StoreError> {
        let sql = format!("SELECT {ACCOUNT_COLUMNS} FROM account WHERE account_id = $id LIMIT 1");
        let mut response = self
            .db
            .query(sql)
            .bind(("id", account_id))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        let mut rows: Vec<AccountRecord> = response.take(0).map_err(db_error)?;
        Ok(rows.pop())
    }

    pub async fn list_accounts(&self) -> Result<Vec<AccountRecord>, StoreError> {
        let sql = format!("SELECT {ACCOUNT_COLUMNS} FROM account");
        let mut response = self
            .db
            .query(sql)
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        let mut rows: Vec<AccountRecord> = response.take(0).map_err(db_error)?;
        rows.sort_by(|left, right| right.created_at.cmp(&left.created_at));
        Ok(rows)
    }

    pub async fn count_accounts(&self) -> Result<i64, StoreError> {
        let mut response = self
            .db
            .query("SELECT account_id FROM account")
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        let rows: Vec<AccountIdRow> = response.take(0).map_err(db_error)?;
        Ok(rows.len() as i64)
    }

    pub async fn update_account_status(
        &self,
        account_id: i64,
        status: AccountStatus,
        reason: Option<&str>,
        suspended_at: Option<&str>,
    ) -> Result<Option<AccountRecord>, StoreError> {
        self.db
            .query(
                "UPDATE account SET status = $status, suspension_reason = $reason, \
                 suspended_at = $suspended_at WHERE account_id = $account_id",
            )
            .bind(("status", status.as_str().to_string()))
            .bind(("reason", reason.map(str::to_string)))
            .bind(("suspended_at", suspended_at.map(str::to_string)))
            .bind(("account_id", account_id))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        self.find_account_by_id(account_id).await
    }

    pub async fn set_account_role(
        &self,
        account_id: i64,
        role: AccountRole,
    ) -> Result<Option<AccountRecord>, StoreError> {
        self.db
            .query("UPDATE account SET role = $role WHERE account_id = $account_id")
            .bind(("role", role.as_str().to_string()))
            .bind(("account_id", account_id))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        self.find_account_by_id(account_id).await
    }

    // ---- Characters ----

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

    pub async fn store_session(
        &self,
        token_hash: &str,
        account_id: i64,
        kind: &str,
        expires_at: &str,
        created_at: &str,
    ) -> Result<(), StoreError> {
        self.db
            .query("DELETE session WHERE token_hash = $token_hash")
            .bind(("token_hash", token_hash.to_string()))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        self.db
            .query(
                "CREATE session SET token_hash = $token_hash, account_id = $account_id, \
                 kind = $kind, expires_at = $expires_at, created_at = $created_at",
            )
            .bind(("token_hash", token_hash.to_string()))
            .bind(("account_id", account_id))
            .bind(("kind", kind.to_string()))
            .bind(("expires_at", expires_at.to_string()))
            .bind(("created_at", created_at.to_string()))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        Ok(())
    }

    pub async fn find_session(
        &self,
        token_hash: &str,
        kind: &str,
    ) -> Result<Option<SessionRecord>, StoreError> {
        let sql = format!(
            "SELECT {SESSION_COLUMNS} FROM session WHERE token_hash = $token_hash AND kind = $kind LIMIT 1"
        );
        let mut response = self
            .db
            .query(sql)
            .bind(("token_hash", token_hash.to_string()))
            .bind(("kind", kind.to_string()))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        let mut rows: Vec<SessionRecord> = response.take(0).map_err(db_error)?;
        Ok(rows.pop())
    }

    pub async fn delete_session(
        &self,
        token_hash: &str,
        kind: &str,
    ) -> Result<Option<SessionRecord>, StoreError> {
        let existing = self.find_session(token_hash, kind).await?;
        if existing.is_some() {
            self.db
                .query("DELETE session WHERE token_hash = $token_hash AND kind = $kind")
                .bind(("token_hash", token_hash.to_string()))
                .bind(("kind", kind.to_string()))
                .await
                .map_err(db_error)?
                .check()
                .map_err(db_error)?;
        }
        Ok(existing)
    }

    pub async fn delete_sessions_for_account(&self, account_id: i64) -> Result<(), StoreError> {
        self.db
            .query("DELETE session WHERE account_id = $account_id")
            .bind(("account_id", account_id))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        Ok(())
    }

    pub async fn consume_ticket(
        &self,
        jti: &str,
        expires_at: &str,
        now: &str,
    ) -> Result<bool, StoreError> {
        self.db
            .query("DELETE ticket_use WHERE expires_at <= $now")
            .bind(("now", now.to_string()))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        let mut response = self
            .db
            .query("SELECT jti FROM ticket_use WHERE jti = $jti LIMIT 1")
            .bind(("jti", jti.to_string()))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        #[derive(Debug, SurrealValue)]
        struct JtiRow {
            jti: String,
        }
        let rows: Vec<JtiRow> = response.take(0).map_err(db_error)?;
        if !rows.is_empty() {
            return Ok(false);
        }
        let response = self
            .db
            .query("CREATE ticket_use SET jti = $jti, expires_at = $expires_at")
            .bind(("jti", jti.to_string()))
            .bind(("expires_at", expires_at.to_string()))
            .await
            .map_err(db_error)?;
        match response.check() {
            Ok(_) => Ok(true),
            Err(error) if is_unique_violation(&error.to_string()) => Ok(false),
            Err(error) => Err(db_error(error)),
        }
    }

    // ---- Servers, snapshots and positions ----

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

    pub async fn balances(&self) -> Result<Vec<crate::models::BalanceRecord>, StoreError> {
        self.db
            .query("SELECT * OMIT id FROM balance")
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?
            .take(0)
            .map_err(db_error)
    }

    pub async fn save_balance(
        &self,
        record: crate::models::BalanceRecord,
        audit: AuditRecord,
    ) -> Result<bool, StoreError> {
        self.db
            .query(
                "RETURN {
          LET $previous = (SELECT VALUE revision FROM balance WHERE archetype = $change.archetype);
          IF ($previous[0] ?? 0) != $change.revision - 1 { RETURN false; };
          UPSERT balance CONTENT $change WHERE archetype = $change.archetype;
          CREATE audit CONTENT $audit;
          RETURN true;
        };",
            )
            .bind(("change", record))
            .bind(("audit", audit))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?
            .take::<Option<bool>>(0)
            .map_err(db_error)?
            .ok_or_else(|| StoreError::Database("missing balance result".into()))
    }

    pub async fn create_realm(
        &self,
        realm: crate::models::RealmRecord,
        audit: AuditRecord,
    ) -> Result<(), StoreError> {
        self.db.query("BEGIN TRANSACTION; CREATE realm CONTENT $realm; CREATE audit CONTENT $audit; COMMIT TRANSACTION;")
            .bind(("realm", realm)).bind(("audit", audit))
            .await.map_err(db_error)?.check().map_err(db_error)?;
        Ok(())
    }

    pub async fn realms(&self) -> Result<Vec<crate::models::RealmRecord>, StoreError> {
        self.db
            .query("SELECT * OMIT id FROM realm ORDER BY name")
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?
            .take(0)
            .map_err(db_error)
    }

    pub async fn maintenance_states(&self) -> Result<Vec<MaintenanceRecord>, StoreError> {
        self.db
            .query("SELECT * OMIT id FROM server_state")
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?
            .take(0)
            .map_err(db_error)
    }

    pub async fn get_maintenance(
        &self,
        server_id: &str,
    ) -> Result<Option<MaintenanceRecord>, StoreError> {
        let mut response = self
            .db
            .query(
                "SELECT server_id, enabled, message, updated_at FROM server_state \
                 WHERE server_id = $server_id LIMIT 1",
            )
            .bind(("server_id", server_id.to_string()))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        let mut rows: Vec<MaintenanceRecord> = response.take(0).map_err(db_error)?;
        Ok(rows.pop())
    }

    pub async fn set_maintenance(
        &self,
        server_id: &str,
        enabled: bool,
        message: Option<&str>,
        updated_at: &str,
    ) -> Result<MaintenanceRecord, StoreError> {
        let existing = self.get_maintenance(server_id).await?;
        if existing.is_some() {
            self.db
                .query(
                    "UPDATE server_state SET enabled = $enabled, message = $message, \
                     updated_at = $updated_at WHERE server_id = $server_id",
                )
                .bind(("enabled", enabled))
                .bind(("message", message.map(str::to_string)))
                .bind(("updated_at", updated_at.to_string()))
                .bind(("server_id", server_id.to_string()))
                .await
                .map_err(db_error)?
                .check()
                .map_err(db_error)?;
        } else {
            self.db
                .query(
                    "CREATE server_state SET server_id = $server_id, enabled = $enabled, \
                     message = $message, updated_at = $updated_at",
                )
                .bind(("server_id", server_id.to_string()))
                .bind(("enabled", enabled))
                .bind(("message", message.map(str::to_string)))
                .bind(("updated_at", updated_at.to_string()))
                .await
                .map_err(db_error)?
                .check()
                .map_err(db_error)?;
        }
        self.get_maintenance(server_id)
            .await?
            .ok_or(StoreError::NotFound)
    }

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

    pub async fn list_news(
        &self,
        locale: String,
        offset: i64,
        limit: i64,
    ) -> Result<Vec<NewsRecord>, StoreError> {
        self.db
            .query(
                "SELECT * OMIT id FROM news WHERE locale = $locale
            ORDER BY published_at DESC, news_id DESC LIMIT $take START $offset",
            )
            .bind(("locale", locale))
            .bind(("take", limit))
            .bind(("offset", offset))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?
            .take(0)
            .map_err(db_error)
    }

    // The audit entry and the publication must commit together.
    pub async fn publish_news(
        &self,
        article: NewsRecord,
        audit: AuditRecord,
    ) -> Result<(), StoreError> {
        self.db
            .query(
                "BEGIN TRANSACTION;
            CREATE news CONTENT $article;
            CREATE audit CONTENT $audit;
            COMMIT TRANSACTION;",
            )
            .bind(("article", article))
            .bind(("audit", audit))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        Ok(())
    }

    pub async fn change_news(
        &self,
        id: String,
        replacement: Option<NewsRecord>,
        audit: AuditRecord,
    ) -> Result<bool, StoreError> {
        // Edits keep the original publication date and position in the feed.
        let change = if replacement.is_some() {
            "UPDATE news SET title = $article.title, body = $article.body,
             category = $article.category, scene = $article.scene, locale = $article.locale
             WHERE news_id = $news_id RETURN AFTER"
        } else {
            "DELETE news WHERE news_id = $news_id RETURN BEFORE"
        };
        // A single statement is transactional and returns just the block's result.
        let sql = format!(
            "RETURN {{
                LET $changed = ({change});
                IF array::len($changed) > 0 {{ CREATE audit CONTENT $audit; }};
                RETURN array::len($changed) > 0;
            }};"
        );
        self.db
            .query(sql)
            .bind(("news_id", id))
            .bind(("article", replacement))
            .bind(("audit", audit))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?
            .take::<Option<bool>>(0)
            .map_err(db_error)?
            .ok_or_else(|| StoreError::Database("missing news mutation result".into()))
    }

    // ---- AI memory & audit ----

    pub async fn create_ai_memory(&self, memory: &AiMemoryRecord) -> Result<(), StoreError> {
        self.db
            .query(
                "CREATE ai_memory SET memory_id = $memory_id, entity_id = $entity_id, \
                 content = $content, importance = $importance, tags = $tags, created_at = $created_at",
            )
            .bind(("memory_id", memory.memory_id.clone()))
            .bind(("entity_id", memory.entity_id.clone()))
            .bind(("content", memory.content.clone()))
            .bind(("importance", memory.importance))
            .bind(("tags", memory.tags.clone()))
            .bind(("created_at", memory.created_at.clone()))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        Ok(())
    }

    pub async fn list_ai_memories(
        &self,
        entity_id: Option<&str>,
        limit: i64,
    ) -> Result<Vec<AiMemoryRecord>, StoreError> {
        let sql = format!("SELECT {MEMORY_COLUMNS} FROM ai_memory");
        let mut response = self
            .db
            .query(sql)
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        let mut rows: Vec<AiMemoryRecord> = response.take(0).map_err(db_error)?;
        if let Some(entity_id) = entity_id {
            rows.retain(|row| row.entity_id == entity_id);
        }
        rows.sort_by(|left, right| right.created_at.cmp(&left.created_at));
        rows.truncate(limit.clamp(1, 200) as usize);
        Ok(rows)
    }

    pub async fn append_audit(&self, audit: &AuditRecord) -> Result<(), StoreError> {
        self.db
            .query(
                "CREATE audit SET audit_id = $audit_id, \
                 administrator_account_id = $administrator_account_id, action = $action, \
                 target = $target, details = $details, created_at = $created_at",
            )
            .bind(("audit_id", audit.audit_id))
            .bind(("administrator_account_id", audit.administrator_account_id))
            .bind(("action", audit.action.clone()))
            .bind(("target", audit.target.clone()))
            .bind(("details", audit.details.clone()))
            .bind(("created_at", audit.created_at.clone()))
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        Ok(())
    }

    pub async fn list_audit(&self, take: i64) -> Result<Vec<AuditRecord>, StoreError> {
        let sql = format!("SELECT {AUDIT_COLUMNS} FROM audit");
        let mut response = self
            .db
            .query(sql)
            .await
            .map_err(db_error)?
            .check()
            .map_err(db_error)?;
        let mut rows: Vec<AuditRecord> = response.take(0).map_err(db_error)?;
        rows.sort_by(|left, right| right.created_at.cmp(&left.created_at));
        rows.truncate(take.clamp(1, 200) as usize);
        Ok(rows)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn existing_characters_without_gauges_still_load() {
        let store = Store::connect(&SurrealConfig::memory()).await.unwrap();
        store
            .db
            .query(
                "CREATE character SET character_id = 'old', account_id = 2, name = 'Lua', \
                 normalized_name = 'lua', archetype = 'priest', gender = 'female', \
                 level = 31, created_at = '2026-01-01T00:00:00Z'",
            )
            .await
            .unwrap()
            .check()
            .unwrap();
        let rows = store.list_characters_by_account(2).await.unwrap();
        assert_eq!(rows[0].level, 31);
        assert_eq!((rows[0].hp_percent, rows[0].mana_percent), (100, 100));
    }
}

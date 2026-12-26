mod accounts;
mod audit;
mod balance;
mod characters;
pub mod exchange;
mod memories;
mod news;
mod presence;
mod realms;
mod sessions;
mod world;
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
            DEFINE INDEX IF NOT EXISTS offer_key ON potion_offer FIELDS offer_id UNIQUE;
            DEFINE INDEX IF NOT EXISTS exchange_operation ON exchange_receipt FIELDS operation UNIQUE;
            DEFINE INDEX IF NOT EXISTS character_clan ON character FIELDS clan;
            FOR $founder IN (SELECT actor,operation FROM exchange_receipt WHERE kind='found' AND previous_clan='' AND current_clan=operation) {
                UPDATE character SET clan_role='leader' WHERE character_id=$founder.actor AND clan=$founder.operation AND clan_role IS NONE;
            };
            DEFINE INDEX IF NOT EXISTS sale_time ON potion_sale FIELDS sold_at;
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

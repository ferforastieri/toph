use surrealdb::types::SurrealValue;
use toph_domain::{Account, AccountRole, AccountStatus, Character};

#[derive(Debug, Clone, SurrealValue)]
pub struct BalanceRecord {
    pub archetype: String,
    pub revision: i64,
    pub payload: String,
}

#[derive(Debug, Clone, SurrealValue)]
pub struct RealmRecord {
    pub server_id: String,
    pub name: String,
    pub normalized_name: String,
    pub region: String,
}

#[derive(Debug, Clone, SurrealValue)]
pub struct NewsRecord {
    pub news_id: String,
    pub published_at: String,
    pub locale: String,
    pub category: String,
    pub title: String,
    pub body: String,
    pub scene: String,
}

#[derive(Debug, Clone, SurrealValue)]
pub struct AccountRecord {
    pub account_id: i64,
    pub user_name: String,
    pub normalized_user_name: String,
    pub password_hash: String,
    pub role: String,
    pub status: String,
    pub suspension_reason: Option<String>,
    pub suspended_at: Option<String>,
    pub created_at: String,
}

impl AccountRecord {
    pub fn role_value(&self) -> AccountRole {
        AccountRole::parse(&self.role).unwrap_or(AccountRole::Player)
    }

    pub fn status_value(&self) -> AccountStatus {
        AccountStatus::parse(&self.status).unwrap_or(AccountStatus::Suspended)
    }

    pub fn is_active(&self) -> bool {
        self.status_value() == AccountStatus::Active
    }

    pub fn is_admin(&self) -> bool {
        self.role_value() == AccountRole::Administrator
    }

    pub fn into_domain(self) -> Account {
        let role = self.role_value();
        let status = self.status_value();
        Account {
            account_id: self.account_id,
            normalized_user_name: self.normalized_user_name,
            user_name: self.user_name,
            password_hash: self.password_hash,
            role,
            status,
            suspension_reason: self.suspension_reason,
            suspended_at: self.suspended_at,
            created_at: self.created_at,
        }
    }
}

#[derive(Debug, Clone, PartialEq, SurrealValue, serde::Serialize, serde::Deserialize)]
pub struct Progress {
    pub level: i64,
    pub hp_percent: i64,
    pub mana_percent: i64,
    pub xp: i64,
    pub crystals: i64,
    pub potions: i64,
}

#[derive(Debug, Clone, SurrealValue)]
pub struct CharacterRecord {
    pub xp: i64,
    pub crystals: i64,
    pub potions: i64,
    pub character_id: String,
    pub account_id: i64,
    pub name: String,
    pub normalized_name: String,
    pub archetype: String,
    pub gender: String,
    pub level: i64,
    pub hp_percent: i64,
    pub mana_percent: i64,
    pub created_at: String,
    pub deletion_scheduled_at: Option<String>,
}

impl CharacterRecord {
    pub fn into_domain(self) -> Character {
        Character {
            character_id: self.character_id,
            account_id: self.account_id,
            name: self.name,
            normalized_name: self.normalized_name,
            archetype: self.archetype,
            gender: self.gender,
            level: self.level,
            hp_percent: self.hp_percent,
            mana_percent: self.mana_percent,
            created_at: self.created_at,
            deletion_scheduled_at: self.deletion_scheduled_at,
        }
    }
}

#[derive(Debug, Clone, SurrealValue)]
pub struct CharacterIdRow {
    pub character_id: String,
}

#[derive(Debug, Clone, SurrealValue)]
pub struct AccountIdRow {
    pub account_id: i64,
}

#[derive(Debug, Clone, SurrealValue)]
pub struct SessionRecord {
    pub token_hash: String,
    pub account_id: i64,
    pub kind: String,
    pub expires_at: String,
    pub created_at: String,
}

#[derive(Debug, Clone, SurrealValue)]
pub struct MaintenanceRecord {
    pub server_id: String,
    pub enabled: bool,
    pub message: Option<String>,
    pub updated_at: String,
}

#[derive(Debug, Clone, SurrealValue)]
pub struct WorldSnapshotRecord {
    pub world_id: String,
    pub tick: i64,
    pub positions_json: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, SurrealValue, serde::Serialize, serde::Deserialize)]
pub struct CharacterPositionRecord {
    pub character_id: String,
    pub world_id: String,
    pub x: f64,
    pub y: f64,
    pub altitude: f64,
    pub updated_at: String,
}

#[derive(Debug, Clone, SurrealValue)]
pub struct AiMemoryRecord {
    pub memory_id: String,
    pub entity_id: String,
    pub content: String,
    pub importance: f64,
    pub tags: Vec<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, SurrealValue)]
pub struct AuditRecord {
    pub audit_id: i64,
    pub administrator_account_id: i64,
    pub action: String,
    pub target: String,
    pub details: String,
    pub created_at: String,
}

#[derive(Debug, Clone)]
pub enum CharacterCreateOutcome {
    Created,
    SlotsFull,
    NameUnavailable,
}

#[derive(Debug, Clone, SurrealValue, serde::Serialize, serde::Deserialize)]
pub struct PlayerCheckpoint {
    pub sequence: i64,
    pub lease: String,
    pub logout: bool,
    pub actor: String,
    pub progress: Progress,
    pub location: CharacterPositionRecord,
}

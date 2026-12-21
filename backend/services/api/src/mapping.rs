use crate::config::GameServerConfig;
use toph_persistence::{
    AccountRecord, AiMemoryRecord, AuditRecord, CharacterRecord, MaintenanceRecord,
};
use toph_protocol::{
    AccountResponse, AdministrationAccountResponse, AdministrationAuditResponse, AiMemoryResponse,
    CharacterResponse, ClientReleaseResponse, GameServerResponse,
};
use toph_releases::ClientReleaseChannel;

pub fn account_response(account: &AccountRecord) -> AccountResponse {
    AccountResponse {
        account_id: account.account_id,
        user_name: account.user_name.clone(),
        role: account.role_value().as_str().to_string(),
        status: account.status_value().as_str().to_string(),
    }
}

pub fn admin_account_response(account: &AccountRecord) -> AdministrationAccountResponse {
    AdministrationAccountResponse {
        account_id: account.account_id,
        user_name: account.user_name.clone(),
        role: account.role_value().as_str().to_string(),
        status: account.status_value().as_str().to_string(),
        suspension_reason: account.suspension_reason.clone(),
        suspended_at: account.suspended_at.clone(),
        created_at: account.created_at.clone(),
    }
}

pub fn character_response(character: &CharacterRecord) -> CharacterResponse {
    CharacterResponse {
        id: character.character_id.clone(),
        name: character.name.clone(),
        archetype: character.archetype.clone(),
        gender: character.gender.clone(),
        level: character.level,
        hp_percent: character.hp_percent,
        mana_percent: character.mana_percent,
        created_at: character.created_at.clone(),
        deletion_scheduled_at: character.deletion_scheduled_at.clone(),
    }
}

pub fn server_response(
    config: &GameServerConfig,
    maintenance: Option<&MaintenanceRecord>,
) -> GameServerResponse {
    let maintenance_enabled = maintenance.is_some_and(|record| record.enabled);
    let maintenance_message = maintenance
        .filter(|record| record.enabled)
        .and_then(|record| record.message.clone());
    GameServerResponse {
        id: config.id.clone(),
        name: config.name.clone(),
        region: config.region.clone(),
        login_endpoint: config.login_endpoint.clone(),
        available: config.available && !maintenance_enabled,
        maintenance_message,
    }
}

pub fn release_response(channel: &ClientReleaseChannel) -> ClientReleaseResponse {
    ClientReleaseResponse {
        version: channel.version.clone(),
        total_size: channel.total_size,
        launcher_url: channel.launcher_url.clone(),
        published_at: channel.published_at.clone(),
    }
}

pub fn audit_response(audit: &AuditRecord) -> AdministrationAuditResponse {
    AdministrationAuditResponse {
        id: audit.audit_id,
        administrator_account_id: audit.administrator_account_id,
        action: audit.action.clone(),
        target: audit.target.clone(),
        details: audit.details.clone(),
        created_at: audit.created_at.clone(),
    }
}

pub fn memory_response(memory: &AiMemoryRecord) -> AiMemoryResponse {
    AiMemoryResponse {
        id: memory.memory_id.clone(),
        entity_id: memory.entity_id.clone(),
        content: memory.content.clone(),
        importance: memory.importance,
        tags: memory.tags.clone(),
        created_at: memory.created_at.clone(),
    }
}

use serde::{Deserialize, Serialize};
pub mod balance;

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewsInput {
    pub locale: String,
    pub category: String,
    pub title: String,
    pub body: String,
    pub scene: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewsResponse {
    pub id: String,
    pub published_at: String,
    #[serde(flatten)]
    pub article: NewsInput,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewsPage {
    pub items: Vec<NewsResponse>,
    pub has_more: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ErrorResponse {
    pub error: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegisterAccountRequest {
    pub user_name: String,
    pub password: String,
    #[serde(default)]
    pub turnstile_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountResponse {
    pub account_id: i64,
    pub user_name: String,
    pub role: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginRequest {
    pub user_name: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginResponse {
    pub access_token: String,
    pub expires_at: String,
    pub refresh_token: String,
    pub refresh_expires_at: String,
    pub account: AccountResponse,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RefreshTokenRequest {
    pub refresh_token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogoutRequest {
    #[serde(default)]
    pub refresh_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCharacterRequest {
    pub name: String,
    pub archetype: String,
    pub gender: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterResponse {
    pub id: String,
    pub name: String,
    pub archetype: String,
    pub gender: String,
    pub level: i64,
    pub hp_percent: i64,
    pub mana_percent: i64,
    pub created_at: String,
    pub deletion_scheduled_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameServerResponse {
    pub id: String,
    pub name: String,
    pub region: String,
    pub login_endpoint: String,
    pub available: bool,
    pub maintenance_message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameTicketRequest {
    pub server_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameTicketResponse {
    pub ticket: String,
    pub expires_at: String,
    pub server: GameServerResponse,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientReleaseResponse {
    pub version: String,
    pub total_size: i64,
    pub launcher_url: String,
    pub published_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientDownloadSessionResponse {
    pub version: String,
    pub total_size: i64,
    pub manifest_url: String,
    pub signature_url: String,
    pub files_base_url: String,
    pub access_token: String,
    pub expires_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdministrationOverviewResponse {
    pub accounts: i64,
    pub characters: i64,
    pub available_servers: i64,
    pub total_servers: i64,
    pub release: Option<ClientReleaseResponse>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdministrationAccountResponse {
    pub account_id: i64,
    pub user_name: String,
    pub role: String,
    pub status: String,
    pub suspension_reason: Option<String>,
    pub suspended_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdministrationAccountPageResponse {
    pub items: Vec<AdministrationAccountResponse>,
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SuspendAccountRequest {
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetMaintenanceRequest {
    pub enabled: bool,
    #[serde(default)]
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MaintenanceResponse {
    pub server_id: String,
    pub enabled: bool,
    pub message: Option<String>,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdministrationAuditResponse {
    pub id: i64,
    pub administrator_account_id: i64,
    pub action: String,
    pub target: String,
    pub details: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateAiMemoryRequest {
    pub entity_id: String,
    pub content: String,
    #[serde(default = "default_importance")]
    pub importance: f64,
    #[serde(default)]
    pub tags: Vec<String>,
}

fn default_importance() -> f64 {
    0.5
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiMemoryResponse {
    pub id: String,
    pub entity_id: String,
    pub content: String,
    pub importance: f64,
    pub tags: Vec<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PositionDto {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CombatView {
    pub hp: i64,
    pub mana: i64,
    pub stats: balance::Stats,
    pub level: i64,
    pub xp: i64,
    pub next_xp: i64,
    pub crystals: i64,
    pub potions: i64,
    pub mobs: Vec<MobView>,
    pub drops: Vec<DropView>,
    pub feedback: String,
    pub feedback_tick: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MobView {
    pub id: u32,
    pub strike_tick: u64,
    pub x: f32,
    pub y: f32,
    pub hp: i64,
    pub max_hp: i64,
    pub casting: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DropView {
    pub id: String,
    pub x: f32,
    pub y: f32,
    pub xp: i64,
    pub crystals: i64,
    pub potions: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerSnapshot {
    pub action_tick: u64,
    pub action: String,
    pub character_id: String,
    pub name: String,
    pub archetype: String,
    pub level: i64,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum ClientMessage {
    Attack { target: u32, skill: bool },
    Collect { drop_id: String },
    Drink,
    Authenticate { ticket: String },
    EnterWorld { character_id: String },
    Move { dx: f32, dy: f32 },
    LeaveWorld,
    Ping,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum ServerMessage {
    Authenticated {
        account_id: i64,
        user_name: String,
        characters: Vec<CharacterResponse>,
    },
    EnteredWorld {
        server_id: String,
        world_id: String,
        character_id: String,
        tick_rate_hz: u32,
        position: PositionDto,
        players: Vec<PlayerSnapshot>,
    },
    Snapshot {
        tick: u64,
        players: Vec<PlayerSnapshot>,
        combat: Box<CombatView>,
    },
    Pong {
        server_time: String,
    },
    Error {
        code: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn websocket_messages_use_tagged_camel_case() {
        let message = ClientMessage::EnterWorld {
            character_id: "abc".into(),
        };
        let json = serde_json::to_string(&message).unwrap();
        assert_eq!(json, r#"{"type":"enter_world","characterId":"abc"}"#);
        let decoded: ClientMessage = serde_json::from_str(&json).unwrap();
        assert!(matches!(decoded, ClientMessage::EnterWorld { .. }));
    }

    #[test]
    fn news_contract_is_flat_and_camel_case() {
        let json = serde_json::json!({"items": [{
            "id": "abc", "publishedAt": "2026-12-01T12:00:00Z", "locale": "pt",
            "category": "Aviso", "title": "Título", "body": "Texto", "scene": "solmar"
        }], "hasMore": false});
        let page: NewsPage = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(serde_json::to_value(page).unwrap(), json);
    }

    #[test]
    fn http_contracts_match_portal_casing() {
        let response = LoginResponse {
            access_token: "a".into(),
            expires_at: "2026-01-01T00:00:00Z".into(),
            refresh_token: "r".into(),
            refresh_expires_at: "2026-02-01T00:00:00Z".into(),
            account: AccountResponse {
                account_id: 7,
                user_name: "Toph".into(),
                role: "Player".into(),
                status: "Active".into(),
            },
        };
        let json = serde_json::to_value(&response).unwrap();
        assert_eq!(json["accessToken"], "a");
        assert_eq!(json["account"]["accountId"], 7);
    }
}

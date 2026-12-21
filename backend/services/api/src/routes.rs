use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::header::{HeaderMap, ORIGIN};
use axum::http::{Method, StatusCode};
use axum::response::{IntoResponse, Response};
use chrono::{Duration, SecondsFormat, Utc};
use serde::Deserialize;
use serde_json::{Value, json};
use toph_domain::{
    Account, Character, CharacterRules, normalize_user_name, validate_password, validate_user_name,
};
use toph_persistence::{AccountRecord, AiMemoryRecord, AuditRecord, CharacterCreateOutcome};
use toph_protocol::{
    AccountResponse, AdministrationAccountPageResponse, AdministrationAccountResponse,
    AdministrationAuditResponse, AdministrationOverviewResponse, AiMemoryResponse,
    CharacterResponse, ClientDownloadSessionResponse, ClientReleaseResponse, CreateAiMemoryRequest,
    CreateCharacterRequest, GameServerResponse, GameTicketRequest, GameTicketResponse,
    LoginRequest, LoginResponse, LogoutRequest, MaintenanceResponse, RefreshTokenRequest,
    RegisterAccountRequest, SetMaintenanceRequest, SuspendAccountRequest,
};
use toph_releases::{ReleaseError, fetch_channel, issue_download_token};
use toph_security::{
    generate_opaque_token, hash_password, hash_token, issue_game_ticket, verify_password,
};
use uuid::Uuid;

use crate::auth::{AdminAccount, AuthAccount, now_rfc3339};
use crate::error::ApiError;
use crate::mapping::{
    account_response, admin_account_response, audit_response, character_response, memory_response,
    release_response, server_response,
};
use crate::state::AppState;

pub(crate) fn new_numeric_id() -> i64 {
    let bytes = *Uuid::new_v4().as_bytes();
    let mut raw = [0_u8; 8];
    raw.copy_from_slice(&bytes[..8]);
    let value = i64::from_le_bytes(raw) & i64::MAX;
    if value == 0 { 1 } else { value }
}

fn client_ip(headers: &HeaderMap) -> String {
    for name in ["cf-connecting-ip", "x-forwarded-for"] {
        if let Some(value) = headers.get(name).and_then(|value| value.to_str().ok()) {
            let first = value.split(',').next().unwrap_or("").trim();
            if !first.is_empty() {
                return first.to_string();
            }
        }
    }
    "local".to_string()
}

async fn hash_password_blocking(password: String) -> Result<String, ApiError> {
    tokio::task::spawn_blocking(move || hash_password(&password))
        .await
        .map_err(|_| ApiError::internal())?
        .map_err(|_| ApiError::internal())
}

async fn verify_password_blocking(password: String, hash: String) -> Result<bool, ApiError> {
    tokio::task::spawn_blocking(move || verify_password(&password, &hash))
        .await
        .map_err(|_| ApiError::internal())
}

async fn fetch_release(state: &AppState) -> Result<toph_releases::ClientReleaseChannel, ApiError> {
    let Some(url) = state.config.release_channel_url.as_deref() else {
        return Err(ApiError::not_found("client_release_unavailable"));
    };
    fetch_channel(&state.http, url)
        .await
        .map_err(|error| match error {
            ReleaseError::NotFound => ApiError::not_found("client_release_unavailable"),
            ReleaseError::InvalidRelease => ApiError::unavailable("invalid_client_release"),
            ReleaseError::Unavailable => {
                ApiError::unavailable("client_release_service_unavailable")
            }
            _ => ApiError::unavailable("client_release_service_unavailable"),
        })
}

async fn issue_login_session(
    state: &AppState,
    account: &AccountRecord,
) -> Result<LoginResponse, ApiError> {
    let now = Utc::now();
    let access_expires = now + Duration::minutes(15);
    let refresh_expires = now + Duration::days(30);
    let access_token = generate_opaque_token();
    let refresh_token = generate_opaque_token();
    let access_hash = hash_token(&access_token);
    let refresh_hash = hash_token(&refresh_token);
    let created_at = now.to_rfc3339_opts(SecondsFormat::Secs, true);
    let access_expires_at = access_expires.to_rfc3339_opts(SecondsFormat::Secs, true);
    let refresh_expires_at = refresh_expires.to_rfc3339_opts(SecondsFormat::Secs, true);
    state
        .store
        .store_session(
            &access_hash,
            account.account_id,
            "access",
            &access_expires_at,
            &created_at,
        )
        .await?;
    state
        .store
        .store_session(
            &refresh_hash,
            account.account_id,
            "refresh",
            &refresh_expires_at,
            &created_at,
        )
        .await?;
    Ok(LoginResponse {
        access_token,
        expires_at: access_expires_at,
        refresh_token,
        refresh_expires_at,
        account: account_response(account),
    })
}

pub async fn health_live() -> Json<Value> {
    Json(json!({"status": "ok"}))
}

pub async fn health_ready(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    state
        .store
        .health()
        .await
        .map_err(|_| ApiError::unavailable("database_unavailable"))?;
    Ok(Json(json!({"status": "ready"})))
}

pub async fn register(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<RegisterAccountRequest>,
) -> Result<(StatusCode, Json<AccountResponse>), ApiError> {
    if !state
        .turnstile
        .verify(
            payload.turnstile_token.as_deref(),
            Some(&client_ip(&headers)),
        )
        .await
    {
        return Err(ApiError::validation("turnstile_failed"));
    }
    let user_name = payload.user_name.trim().to_string();
    if !validate_user_name(&user_name) {
        return Err(ApiError::validation("invalid_account_name"));
    }
    if !validate_password(&payload.password) {
        return Err(ApiError::validation("invalid_password"));
    }
    let password_hash = hash_password_blocking(payload.password).await?;
    let account = Account::new(new_numeric_id(), &user_name, password_hash, now_rfc3339());
    if !state.store.create_account(&account).await? {
        return Err(ApiError::conflict("account_name_unavailable"));
    }
    let record = state
        .store
        .find_account_by_id(account.account_id)
        .await?
        .ok_or_else(ApiError::internal)?;
    Ok((StatusCode::CREATED, Json(account_response(&record))))
}

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, ApiError> {
    let normalized = normalize_user_name(&payload.user_name);
    let account = state
        .store
        .find_account_by_normalized_name(&normalized)
        .await?
        .ok_or_else(|| ApiError::unauthorized("invalid_credentials"))?;
    if !verify_password_blocking(payload.password, account.password_hash.clone()).await? {
        return Err(ApiError::unauthorized("invalid_credentials"));
    }
    if !account.is_active() {
        return Err(ApiError::unauthorized("account_suspended"));
    }
    Ok(Json(issue_login_session(&state, &account).await?))
}

pub async fn me(AuthAccount(account): AuthAccount) -> Json<AccountResponse> {
    Json(account_response(&account))
}

pub async fn refresh(
    State(state): State<AppState>,
    Json(payload): Json<RefreshTokenRequest>,
) -> Result<Json<LoginResponse>, ApiError> {
    let token_hash = hash_token(payload.refresh_token.trim());
    let session = state
        .store
        .find_session(&token_hash, "refresh")
        .await?
        .filter(|session| session.expires_at > now_rfc3339())
        .ok_or_else(|| ApiError::unauthorized("invalid_refresh_token"))?;
    state.store.delete_session(&token_hash, "refresh").await?;
    let Some(account) = state.store.find_account_by_id(session.account_id).await? else {
        return Err(ApiError::unauthorized("invalid_refresh_token"));
    };
    if !account.is_active() {
        state
            .store
            .delete_sessions_for_account(account.account_id)
            .await?;
        return Err(ApiError::unauthorized("invalid_refresh_token"));
    }
    Ok(Json(issue_login_session(&state, &account).await?))
}

pub async fn logout(
    State(state): State<AppState>,
    Json(payload): Json<LogoutRequest>,
) -> Result<StatusCode, ApiError> {
    if let Some(token) = payload
        .refresh_token
        .filter(|value| !value.trim().is_empty())
    {
        state
            .store
            .delete_session(&hash_token(token.trim()), "refresh")
            .await?;
    }
    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_characters(
    State(state): State<AppState>,
    AuthAccount(account): AuthAccount,
) -> Result<Json<Vec<CharacterResponse>>, ApiError> {
    let characters = state
        .store
        .list_characters_by_account(account.account_id)
        .await?;
    Ok(Json(characters.iter().map(character_response).collect()))
}

pub async fn create_character(
    State(state): State<AppState>,
    AuthAccount(account): AuthAccount,
    Json(payload): Json<CreateCharacterRequest>,
) -> Result<(StatusCode, Json<CharacterResponse>), ApiError> {
    let name = payload.name.trim();
    CharacterRules::validate(name, &payload.archetype, &payload.gender)
        .map_err(ApiError::validation)?;
    let character = Character::new(
        Uuid::new_v4().to_string(),
        account.account_id,
        name,
        &payload.archetype,
        &payload.gender,
        now_rfc3339(),
    );
    match state.store.create_character(&character).await? {
        CharacterCreateOutcome::Created => {}
        CharacterCreateOutcome::SlotsFull => {
            return Err(ApiError::conflict("character_slots_full"));
        }
        CharacterCreateOutcome::NameUnavailable => {
            return Err(ApiError::conflict("character_name_unavailable"));
        }
    }
    let record = state
        .store
        .find_character_for_account(account.account_id, &character.character_id)
        .await?
        .ok_or_else(ApiError::internal)?;
    Ok((StatusCode::CREATED, Json(character_response(&record))))
}

pub async fn delete_character(
    State(state): State<AppState>,
    AuthAccount(account): AuthAccount,
    Path(character_id): Path<String>,
) -> Result<Json<CharacterResponse>, ApiError> {
    let scheduled_at = (Utc::now() + Duration::days(CharacterRules::DELETION_GRACE_DAYS))
        .to_rfc3339_opts(SecondsFormat::Secs, true);
    let record = state
        .store
        .schedule_character_deletion(account.account_id, &character_id, &scheduled_at)
        .await?
        .ok_or_else(|| ApiError::not_found("character_not_found"))?;
    Ok(Json(character_response(&record)))
}

pub async fn restore_character(
    State(state): State<AppState>,
    AuthAccount(account): AuthAccount,
    Path(character_id): Path<String>,
) -> Result<Json<CharacterResponse>, ApiError> {
    let record = state
        .store
        .restore_character(account.account_id, &character_id)
        .await?
        .ok_or_else(|| ApiError::not_found("character_not_found"))?;
    Ok(Json(character_response(&record)))
}

async fn servers(state: &AppState) -> Result<Vec<GameServerResponse>, ApiError> {
    let primary = &state.config.game_server;
    let states = state.store.maintenance_states().await?;
    let status = |server: &crate::config::GameServerConfig| {
        server_response(server, states.iter().find(|m| m.server_id == server.id))
    };
    let mut list = vec![status(primary)];
    for realm in state.store.realms().await? {
        list.push(status(&crate::config::GameServerConfig {
            id: realm.server_id,
            name: realm.name,
            region: realm.region,
            ..primary.clone()
        }));
    }
    Ok(list)
}

#[derive(Deserialize)]
pub struct NewRealm {
    name: String,
    region: String,
}

pub async fn create_realm(
    State(state): State<AppState>,
    admin: AdminAccount,
    Json(input): Json<NewRealm>,
) -> Result<(StatusCode, Json<GameServerResponse>), ApiError> {
    let name = input.name.split_whitespace().collect::<Vec<_>>().join(" ");
    let region = input.region.trim().to_ascii_uppercase();
    if !(2..=40).contains(&name.chars().count())
        || !name
            .chars()
            .all(|c| c.is_alphanumeric() || " -".contains(c))
        || !(2..=12).contains(&region.len())
        || !region
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-')
    {
        return Err(ApiError::validation("invalid_realm"));
    }
    let normalized_name = name.to_lowercase();
    if servers(&state)
        .await?
        .iter()
        .any(|s| s.name.to_lowercase() == normalized_name)
    {
        return Err(ApiError::conflict("realm_exists"));
    }
    let id = Uuid::new_v4().to_string();
    let record = toph_persistence::models::RealmRecord {
        server_id: id.clone(),
        name: name.clone(),
        normalized_name,
        region: region.clone(),
    };
    state
        .store
        .create_realm(
            record,
            AuditRecord {
                audit_id: new_numeric_id(),
                administrator_account_id: admin.0.account_id,
                action: "server.create".into(),
                target: id.clone(),
                details: json!({"name":name,"region":region}).to_string(),
                created_at: now_rfc3339(),
            },
        )
        .await?;
    Ok((
        StatusCode::CREATED,
        Json(server_response(
            &crate::config::GameServerConfig {
                id,
                name,
                region,
                ..state.config.game_server.clone()
            },
            None,
        )),
    ))
}

pub async fn list_game_servers(
    State(state): State<AppState>,
) -> Result<Json<Vec<GameServerResponse>>, ApiError> {
    Ok(Json(servers(&state).await?))
}

pub async fn create_game_ticket(
    State(state): State<AppState>,
    AuthAccount(account): AuthAccount,
    Json(payload): Json<GameTicketRequest>,
) -> Result<Json<GameTicketResponse>, ApiError> {
    let server = servers(&state)
        .await?
        .into_iter()
        .find(|s| s.id == payload.server_id)
        .ok_or_else(|| ApiError::not_found("server_not_found"))?;
    if !server.available {
        return Err(ApiError::conflict("server_unavailable"));
    }
    let (ticket, expires_at) = issue_game_ticket(
        &state.config.game_ticket_signing_key,
        account.account_id,
        &server.id,
        120,
    )
    .map_err(|_| ApiError::internal())?;
    Ok(Json(GameTicketResponse {
        ticket,
        expires_at,
        server,
    }))
}

pub async fn latest_release(
    State(state): State<AppState>,
) -> Result<Json<ClientReleaseResponse>, ApiError> {
    let channel = fetch_release(&state).await?;
    Ok(Json(release_response(&channel)))
}

pub async fn create_download_session(
    State(state): State<AppState>,
    AuthAccount(account): AuthAccount,
) -> Result<Json<ClientDownloadSessionResponse>, ApiError> {
    let channel = fetch_release(&state).await?;
    let (access_token, expires_at) = issue_download_token(
        &state.config.download_signing_key_base64,
        account.account_id,
        &channel.version,
    )
    .map_err(|_| ApiError::unavailable("download_authorization_unavailable"))?;
    Ok(Json(ClientDownloadSessionResponse {
        version: channel.version,
        total_size: channel.total_size,
        manifest_url: channel.manifest_url,
        signature_url: channel.signature_url,
        files_base_url: channel.files_base_url,
        access_token,
        expires_at,
    }))
}

pub async fn admin_overview(
    State(state): State<AppState>,
    _admin: AdminAccount,
) -> Result<Json<AdministrationOverviewResponse>, ApiError> {
    let accounts = state.store.count_accounts().await?;
    let characters = state.store.count_characters().await?;
    let servers = servers(&state).await?;
    let release = fetch_release(&state)
        .await
        .ok()
        .map(|channel| release_response(&channel));
    Ok(Json(AdministrationOverviewResponse {
        accounts,
        characters,
        available_servers: servers.iter().filter(|s| s.available).count() as i64,
        total_servers: servers.len() as i64,
        release,
    }))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminAccountsQuery {
    query: Option<String>,
    page: Option<i64>,
    page_size: Option<i64>,
}

pub async fn admin_accounts(
    State(state): State<AppState>,
    _admin: AdminAccount,
    Query(params): Query<AdminAccountsQuery>,
) -> Result<Json<AdministrationAccountPageResponse>, ApiError> {
    let filter = params.query.unwrap_or_default().trim().to_lowercase();
    let page = params.page.unwrap_or(1).max(1);
    let page_size = params.page_size.unwrap_or(20).clamp(1, 100);
    let accounts = state.store.list_accounts().await?;
    let filtered: Vec<AccountRecord> = accounts
        .into_iter()
        .filter(|account| filter.is_empty() || account.user_name.to_lowercase().contains(&filter))
        .collect();
    let total = filtered.len() as i64;
    let items = filtered
        .iter()
        .skip(((page - 1) * page_size) as usize)
        .take(page_size as usize)
        .map(admin_account_response)
        .collect();
    Ok(Json(AdministrationAccountPageResponse {
        items,
        total,
        page,
        page_size,
    }))
}

pub async fn admin_characters(
    State(state): State<AppState>,
    _admin: AdminAccount,
    Path(account_id): Path<i64>,
) -> Result<Json<Vec<CharacterResponse>>, ApiError> {
    if state.store.find_account_by_id(account_id).await?.is_none() {
        return Err(ApiError::not_found("account_not_found"));
    }
    let characters = state.store.list_characters_by_account(account_id).await?;
    Ok(Json(characters.iter().map(character_response).collect()))
}

async fn append_admin_audit(
    state: &AppState,
    administrator_account_id: i64,
    action: &str,
    target: String,
    details: String,
) -> Result<(), ApiError> {
    state
        .store
        .append_audit(&AuditRecord {
            audit_id: new_numeric_id(),
            administrator_account_id,
            action: action.to_string(),
            target,
            details,
            created_at: now_rfc3339(),
        })
        .await?;
    Ok(())
}

pub async fn admin_suspend(
    State(state): State<AppState>,
    admin: AdminAccount,
    Path(account_id): Path<i64>,
    Json(payload): Json<SuspendAccountRequest>,
) -> Result<Json<AdministrationAccountResponse>, ApiError> {
    let reason = payload.reason.trim();
    if reason.is_empty() {
        return Err(ApiError::validation("suspension_reason_required"));
    }
    let Some(_account) = state.store.find_account_by_id(account_id).await? else {
        return Err(ApiError::not_found("account_not_found"));
    };
    let now = now_rfc3339();
    let updated = state
        .store
        .update_account_status(
            account_id,
            toph_domain::AccountStatus::Suspended,
            Some(reason),
            Some(&now),
        )
        .await?
        .ok_or_else(|| ApiError::not_found("account_not_found"))?;
    state.store.delete_sessions_for_account(account_id).await?;
    append_admin_audit(
        &state,
        admin.0.account_id,
        "account.suspend",
        account_id.to_string(),
        reason.to_string(),
    )
    .await?;
    Ok(Json(admin_account_response(&updated)))
}

pub async fn admin_restore(
    State(state): State<AppState>,
    admin: AdminAccount,
    Path(account_id): Path<i64>,
) -> Result<Json<AdministrationAccountResponse>, ApiError> {
    let updated = state
        .store
        .update_account_status(account_id, toph_domain::AccountStatus::Active, None, None)
        .await?
        .ok_or_else(|| ApiError::not_found("account_not_found"))?;
    append_admin_audit(
        &state,
        admin.0.account_id,
        "account.restore",
        account_id.to_string(),
        String::new(),
    )
    .await?;
    Ok(Json(admin_account_response(&updated)))
}

pub async fn admin_delete_character(
    State(state): State<AppState>,
    admin: AdminAccount,
    Path((account_id, character_id)): Path<(i64, String)>,
) -> Result<Json<CharacterResponse>, ApiError> {
    let scheduled_at = (Utc::now() + Duration::days(CharacterRules::DELETION_GRACE_DAYS))
        .to_rfc3339_opts(SecondsFormat::Secs, true);
    let record = state
        .store
        .schedule_character_deletion(account_id, &character_id, &scheduled_at)
        .await?
        .ok_or_else(|| ApiError::not_found("character_not_found"))?;
    append_admin_audit(
        &state,
        admin.0.account_id,
        "character.schedule_delete",
        format!("{account_id}/{character_id}"),
        String::new(),
    )
    .await?;
    Ok(Json(character_response(&record)))
}

pub async fn admin_restore_character(
    State(state): State<AppState>,
    admin: AdminAccount,
    Path((account_id, character_id)): Path<(i64, String)>,
) -> Result<Json<CharacterResponse>, ApiError> {
    let record = state
        .store
        .restore_character(account_id, &character_id)
        .await?
        .ok_or_else(|| ApiError::not_found("character_not_found"))?;
    append_admin_audit(
        &state,
        admin.0.account_id,
        "character.restore",
        format!("{account_id}/{character_id}"),
        String::new(),
    )
    .await?;
    Ok(Json(character_response(&record)))
}

pub async fn admin_maintenance(
    State(state): State<AppState>,
    admin: AdminAccount,
    Path(server_id): Path<String>,
    Json(payload): Json<SetMaintenanceRequest>,
) -> Result<Json<MaintenanceResponse>, ApiError> {
    if !servers(&state).await?.iter().any(|s| s.id == server_id) {
        return Err(ApiError::not_found("server_not_found"));
    }
    let message = payload
        .message
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    let updated_at = now_rfc3339();
    let record = state
        .store
        .set_maintenance(&server_id, payload.enabled, message.as_deref(), &updated_at)
        .await?;
    append_admin_audit(
        &state,
        admin.0.account_id,
        "server.maintenance",
        server_id.clone(),
        if payload.enabled {
            message.clone().unwrap_or_else(|| "enabled".into())
        } else {
            "disabled".into()
        },
    )
    .await?;
    Ok(Json(MaintenanceResponse {
        server_id: record.server_id,
        enabled: record.enabled,
        message: record.message,
        updated_at: record.updated_at,
    }))
}

#[derive(Debug, Deserialize)]
pub struct TakeQuery {
    take: Option<i64>,
}

pub async fn admin_audit(
    State(state): State<AppState>,
    _admin: AdminAccount,
    Query(params): Query<TakeQuery>,
) -> Result<Json<Vec<AdministrationAuditResponse>>, ApiError> {
    let audit = state.store.list_audit(params.take.unwrap_or(30)).await?;
    Ok(Json(audit.iter().map(audit_response).collect()))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoryQuery {
    entity_id: Option<String>,
    limit: Option<i64>,
}

pub async fn admin_list_memories(
    State(state): State<AppState>,
    _admin: AdminAccount,
    Query(params): Query<MemoryQuery>,
) -> Result<Json<Vec<AiMemoryResponse>>, ApiError> {
    let memories = state
        .store
        .list_ai_memories(
            params
                .entity_id
                .as_deref()
                .filter(|value| !value.trim().is_empty()),
            params.limit.unwrap_or(50),
        )
        .await?;
    Ok(Json(memories.iter().map(memory_response).collect()))
}

pub async fn admin_create_memory(
    State(state): State<AppState>,
    _admin: AdminAccount,
    Json(payload): Json<CreateAiMemoryRequest>,
) -> Result<(StatusCode, Json<AiMemoryResponse>), ApiError> {
    let entity_id = payload.entity_id.trim();
    let content = payload.content.trim();
    if entity_id.is_empty() || entity_id.len() > 128 {
        return Err(ApiError::validation("invalid_entity_id"));
    }
    if content.is_empty() || content.len() > 4000 {
        return Err(ApiError::validation("invalid_memory_content"));
    }
    if !payload.importance.is_finite() || !(0.0..=1.0).contains(&payload.importance) {
        return Err(ApiError::validation("invalid_importance"));
    }
    if payload.tags.len() > 20 {
        return Err(ApiError::validation("too_many_tags"));
    }
    let tags = payload
        .tags
        .into_iter()
        .map(|tag| tag.trim().to_string())
        .filter(|tag| !tag.is_empty())
        .collect::<Vec<_>>();
    let memory = AiMemoryRecord {
        memory_id: Uuid::new_v4().to_string(),
        entity_id: entity_id.to_string(),
        content: content.to_string(),
        importance: payload.importance,
        tags,
        created_at: now_rfc3339(),
    };
    state.store.create_ai_memory(&memory).await?;
    Ok((StatusCode::CREATED, Json(memory_response(&memory))))
}

pub async fn request_guard(
    State(state): State<AppState>,
    request: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    let method = request.method().clone();
    let path = request.uri().path().to_string();
    if !path.starts_with("/health/") {
        if matches!(
            method,
            Method::POST | Method::PUT | Method::PATCH | Method::DELETE
        ) && let Some(origin) = request
            .headers()
            .get(ORIGIN)
            .and_then(|value| value.to_str().ok())
        {
            let allowed = state
                .config
                .allowed_origins
                .iter()
                .any(|allowed| allowed.eq_ignore_ascii_case(origin));
            if !allowed {
                return ApiError::forbidden("origin_not_allowed").into_response();
            }
        }
        let key = format!(
            "{}:{}:{}",
            client_ip(request.headers()),
            method.as_str(),
            path
        );
        if let Err(retry_after) = state.rate_limiter.check(&key) {
            return crate::error::retry_after_response(
                ApiError::too_many_requests("rate_limited"),
                retry_after,
                state.rate_limiter.limit(),
            );
        }
    }
    next.run(request).await
}

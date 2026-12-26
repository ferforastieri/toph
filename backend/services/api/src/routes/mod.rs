mod auth;
pub use auth::*;
mod characters;
pub use characters::*;
mod realms;
pub use realms::*;
mod downloads;
pub use downloads::*;
mod admin;
pub use admin::*;
mod memories;
use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::header::{HeaderMap, ORIGIN};
use axum::http::{Method, StatusCode};
use axum::response::{IntoResponse, Response};
use chrono::{Duration, SecondsFormat, Utc};
pub use memories::*;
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

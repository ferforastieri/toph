use axum::extract::FromRequestParts;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use chrono::{SecondsFormat, Utc};
use toph_persistence::AccountRecord;
use toph_security::hash_token;

use crate::error::ApiError;
use crate::state::AppState;

pub fn now_rfc3339() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true)
}

pub struct AuthAccount(pub AccountRecord);

impl FromRequestParts<AppState> for AuthAccount {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let header = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .ok_or_else(|| ApiError::unauthorized("authentication_required"))?;
        let token = header
            .strip_prefix("Bearer ")
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| ApiError::unauthorized("authentication_required"))?;
        let token_hash = hash_token(token);
        let session = state
            .store
            .find_session(&token_hash, "access")
            .await
            .map_err(ApiError::from)?
            .ok_or_else(|| ApiError::unauthorized("invalid_access_token"))?;
        if session.expires_at <= now_rfc3339() {
            return Err(ApiError::unauthorized("invalid_access_token"));
        }
        let account = state
            .store
            .find_account_by_id(session.account_id)
            .await
            .map_err(ApiError::from)?
            .ok_or_else(|| ApiError::unauthorized("invalid_access_token"))?;
        if !account.is_active() {
            return Err(ApiError::unauthorized("account_suspended"));
        }
        Ok(Self(account))
    }
}

pub struct AdminAccount(pub AccountRecord);

impl FromRequestParts<AppState> for AdminAccount {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let AuthAccount(account) = AuthAccount::from_request_parts(parts, state).await?;
        if !account.is_admin() {
            return Err(ApiError::forbidden("administrator_required"));
        }
        Ok(Self(account))
    }
}

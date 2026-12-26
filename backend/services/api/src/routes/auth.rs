use super::*;

pub(super) async fn hash_password_blocking(password: String) -> Result<String, ApiError> {
    tokio::task::spawn_blocking(move || hash_password(&password))
        .await
        .map_err(|_| ApiError::internal())?
        .map_err(|_| ApiError::internal())
}

pub(super) async fn verify_password_blocking(
    password: String,
    hash: String,
) -> Result<bool, ApiError> {
    tokio::task::spawn_blocking(move || verify_password(&password, &hash))
        .await
        .map_err(|_| ApiError::internal())
}

pub(super) async fn issue_login_session(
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

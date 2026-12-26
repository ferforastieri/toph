use super::*;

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

pub(super) async fn append_admin_audit(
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

use super::*;

pub(super) async fn servers(state: &AppState) -> Result<Vec<GameServerResponse>, ApiError> {
    let primary = &state.config.game_server;
    let states = state.store.maintenance_states().await?;
    let status = |server: &crate::config::GameServerConfig| {
        let mut response =
            server_response(server, states.iter().find(|m| m.server_id == server.id));
        response.login_endpoint = state
            .config
            .routes
            .endpoint(&server.id, &primary.login_endpoint)
            .to_owned();
        response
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

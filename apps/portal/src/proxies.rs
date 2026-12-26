use super::*;

// ---------------------------------------------------------------------------
// JSON API proxies
// ---------------------------------------------------------------------------

pub(super) fn backend_json_response(
    response: &api::BackendResponse,
    extra_no_store: bool,
) -> Response {
    let status = StatusCode::from_u16(response.status.as_u16()).unwrap_or(StatusCode::BAD_GATEWAY);
    let mut out = (status, response.body.clone()).into_response();
    let content_type = response
        .headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("application/json");
    if let Ok(value) = HeaderValue::from_str(content_type) {
        out.headers_mut().insert(header::CONTENT_TYPE, value);
    }
    for name in ["retry-after", "ratelimit-limit", "ratelimit-remaining"] {
        if let Some(value) = response.headers.get(name) {
            out.headers_mut().insert(name, value.clone());
        }
    }
    if extra_no_store {
        out.headers_mut()
            .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    }
    out
}

pub(super) async fn api_game_servers(State(state): State<AppState>) -> Response {
    match state
        .backend
        .send(Method::GET, "/v1/game-servers", None, None, &[])
        .await
    {
        Ok(response) => backend_json_response(&response, false),
        Err(_) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": "service_unavailable" })),
        )
            .into_response(),
    }
}

pub(super) async fn api_news(State(state): State<AppState>, uri: Uri) -> Response {
    let path = format!(
        "/v1/news{}",
        uri.query()
            .map(|query| format!("?{query}"))
            .unwrap_or_default()
    );
    match state
        .backend
        .send(Method::GET, &path, None, None, &[])
        .await
    {
        Ok(response) => backend_json_response(&response, true),
        Err(_) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": "service_unavailable" })),
        )
            .into_response(),
    }
}

pub(super) async fn api_release_latest(State(state): State<AppState>) -> Response {
    match state
        .backend
        .send(
            Method::GET,
            "/v1/client-releases/windows/latest",
            None,
            None,
            &[],
        )
        .await
    {
        Ok(response) => backend_json_response(&response, false),
        Err(_) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": "service_unavailable" })),
        )
            .into_response(),
    }
}

pub(super) async fn api_account(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let ctx = load_session(&state, &headers).await;
    let Some(access) = ctx.access() else {
        let mut response = (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "session_expired" })),
        )
            .into_response();
        response = append_cookies(response, &ctx.set_cookies);
        return response;
    };
    match state.backend.me(access).await {
        Ok(account) => {
            let mut response = Json(json!(account)).into_response();
            response = append_cookies(response, &ctx.set_cookies);
            response
        }
        Err(error) => {
            let mut response = (
                StatusCode::from_u16(error.status).unwrap_or(StatusCode::BAD_GATEWAY),
                Json(json!({ "error": error.code })),
            )
                .into_response();
            response = append_cookies(response, &ctx.set_cookies);
            response
        }
    }
}

pub(super) async fn api_game_tickets(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: String,
) -> Response {
    if headers
        .get("sec-fetch-site")
        .and_then(|value| value.to_str().ok())
        == Some("cross-site")
    {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({ "error": "invalid_request" })),
        )
            .into_response();
    }
    let content_type = headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .unwrap_or("");
    if content_type != "application/json" {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({ "error": "invalid_request" })),
        )
            .into_response();
    }
    let parsed: Value = match serde_json::from_str(&body) {
        Ok(value) => value,
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": "invalid_server" })),
            )
                .into_response();
        }
    };
    let server_id = parsed
        .get("serverId")
        .and_then(|value| value.as_str())
        .unwrap_or("");
    if server_id.is_empty() || server_id.len() > 128 {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid_server" })),
        )
            .into_response();
    }
    let session = load_session(&state, &headers).await;
    let Some(access) = session.access().map(|value| value.to_string()) else {
        let mut response = (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "session_expired" })),
        )
            .into_response();
        response = append_cookies(response, &session.set_cookies);
        return response;
    };
    match state.backend.game_ticket(&access, server_id).await {
        Ok(ticket) => {
            let mut response = Json(json!(ticket)).into_response();
            response.headers_mut().insert(
                header::CACHE_CONTROL,
                HeaderValue::from_static("private, no-store"),
            );
            append_cookies(response, &session.set_cookies)
        }
        Err(error) => {
            let status = StatusCode::from_u16(error.status).unwrap_or(StatusCode::BAD_GATEWAY);
            let mut response = (status, Json(json!({ "error": error.code }))).into_response();
            response.headers_mut().insert(
                header::CACHE_CONTROL,
                HeaderValue::from_static("private, no-store"),
            );
            append_cookies(response, &session.set_cookies)
        }
    }
}

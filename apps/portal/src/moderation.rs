use super::*;

pub(super) async fn action_admin_account_suspend(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    if !same_origin_ok(&state, &headers) {
        return forbidden();
    }
    let (session, access, locale) = match require_admin(&state, &headers).await {
        Ok(value) => value,
        Err(response) => return response,
    };
    let Ok(account_id) = id.parse::<i64>() else {
        return admin_redirect(
            &state,
            &session,
            locale,
            &[("erro", "invalid_request".into())],
            "#contas",
        );
    };
    let reason = form
        .get("reason")
        .map(|value| value.trim().to_string())
        .unwrap_or_default();
    match state
        .backend
        .admin_suspend(&access, account_id, &reason)
        .await
    {
        Ok(()) => admin_redirect(
            &state,
            &session,
            locale,
            &[("ok", "accountSuspended".into())],
            "#contas",
        ),
        Err(error) => admin_redirect(&state, &session, locale, &[("erro", error.code)], "#contas"),
    }
}

pub(super) async fn action_admin_account_restore(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Response {
    if !same_origin_ok(&state, &headers) {
        return forbidden();
    }
    let (session, access, locale) = match require_admin(&state, &headers).await {
        Ok(value) => value,
        Err(response) => return response,
    };
    let Ok(account_id) = id.parse::<i64>() else {
        return admin_redirect(
            &state,
            &session,
            locale,
            &[("erro", "invalid_request".into())],
            "#contas",
        );
    };
    match state.backend.admin_restore(&access, account_id).await {
        Ok(()) => admin_redirect(
            &state,
            &session,
            locale,
            &[("ok", "accountRestored".into())],
            "#contas",
        ),
        Err(error) => admin_redirect(&state, &session, locale, &[("erro", error.code)], "#contas"),
    }
}

pub(super) async fn action_admin_character_delete(
    State(state): State<AppState>,
    Path((id, character_id)): Path<(String, String)>,
    headers: HeaderMap,
) -> Response {
    if !same_origin_ok(&state, &headers) {
        return forbidden();
    }
    let (session, access, locale) = match require_admin(&state, &headers).await {
        Ok(value) => value,
        Err(response) => return response,
    };
    let Ok(account_id) = id.parse::<i64>() else {
        return admin_redirect(
            &state,
            &session,
            locale,
            &[("erro", "invalid_request".into())],
            "#contas",
        );
    };
    match state
        .backend
        .admin_delete_character(&access, account_id, &character_id)
        .await
    {
        Ok(()) => admin_redirect(
            &state,
            &session,
            locale,
            &[
                ("conta", account_id.to_string()),
                ("ok", "characterScheduled".into()),
            ],
            "#conta-personagens",
        ),
        Err(error) => admin_redirect(
            &state,
            &session,
            locale,
            &[("conta", account_id.to_string()), ("erro", error.code)],
            "#conta-personagens",
        ),
    }
}

pub(super) async fn action_admin_character_restore(
    State(state): State<AppState>,
    Path((id, character_id)): Path<(String, String)>,
    headers: HeaderMap,
) -> Response {
    if !same_origin_ok(&state, &headers) {
        return forbidden();
    }
    let (session, access, locale) = match require_admin(&state, &headers).await {
        Ok(value) => value,
        Err(response) => return response,
    };
    let Ok(account_id) = id.parse::<i64>() else {
        return admin_redirect(
            &state,
            &session,
            locale,
            &[("erro", "invalid_request".into())],
            "#contas",
        );
    };
    match state
        .backend
        .admin_restore_character(&access, account_id, &character_id)
        .await
    {
        Ok(()) => admin_redirect(
            &state,
            &session,
            locale,
            &[
                ("conta", account_id.to_string()),
                ("ok", "characterRestored".into()),
            ],
            "#conta-personagens",
        ),
        Err(error) => admin_redirect(
            &state,
            &session,
            locale,
            &[("conta", account_id.to_string()), ("erro", error.code)],
            "#conta-personagens",
        ),
    }
}

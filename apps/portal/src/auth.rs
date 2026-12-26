use super::*;

// ---------------------------------------------------------------------------
// Form actions
// ---------------------------------------------------------------------------

pub(super) async fn action_login(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    if !same_origin_ok(&state, &headers) {
        return forbidden();
    }
    let locale = request_locale(&headers);
    let user_name = form
        .get("userName")
        .map(|value| value.trim().to_string())
        .unwrap_or_default();
    let password = form.get("password").cloned().unwrap_or_default();
    let retorno = safe_retorno(form.get("retorno"));
    match state
        .backend
        .login(&user_name, &password, client_ip(&headers).as_deref())
        .await
    {
        Ok(session_value) => {
            let session = SessionCtx::from_session(&state, session_value);
            let target = retorno.unwrap_or_else(|| localized_path(locale, &Page::Account));
            redirect(&target, &session, &state, Some(locale.code()))
        }
        Err(error) => {
            let mut location = format!(
                "{}?erro={}&user={}",
                localized_path(locale, &Page::Login),
                urlencoding::encode(&error.code),
                urlencoding::encode(&user_name)
            );
            if let Some(retry) = error.retry_after {
                location.push_str(&format!("&retryAfter={retry}"));
            }
            if let Some(retorno) = retorno {
                location.push_str(&format!("&retorno={}", urlencoding::encode(&retorno)));
            }
            redirect(
                &location,
                &SessionCtx::default(),
                &state,
                Some(locale.code()),
            )
        }
    }
}

pub(super) async fn action_register(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    if !same_origin_ok(&state, &headers) {
        return forbidden();
    }
    let locale = request_locale(&headers);
    let user_name = form
        .get("userName")
        .map(|value| value.trim().to_string())
        .unwrap_or_default();
    let password = form.get("password").cloned().unwrap_or_default();
    let confirmation = form
        .get("passwordConfirmation")
        .cloned()
        .unwrap_or_default();
    let turnstile_token = form.get("turnstileToken").cloned().unwrap_or_default();
    let retorno = safe_retorno(form.get("retorno"));
    let error_location = |code: &str| -> String {
        let mut location = format!(
            "{}?erro={}&user={}",
            localized_path(locale, &Page::Register),
            urlencoding::encode(code),
            urlencoding::encode(&user_name)
        );
        if let Some(retorno) = &retorno {
            location.push_str(&format!("&retorno={}", urlencoding::encode(retorno)));
        }
        location
    };
    if password != confirmation {
        return redirect(
            &error_location("password_mismatch"),
            &SessionCtx::default(),
            &state,
            Some(locale.code()),
        );
    }
    if state.turnstile_site_key.is_some() && turnstile_token.trim().is_empty() {
        return redirect(
            &error_location("turnstile_required"),
            &SessionCtx::default(),
            &state,
            Some(locale.code()),
        );
    }
    let token = if turnstile_token.trim().is_empty() {
        None
    } else {
        Some(turnstile_token.as_str())
    };
    if let Err(error) = state
        .backend
        .register(&user_name, &password, token, client_ip(&headers).as_deref())
        .await
    {
        return redirect(
            &error_location(&error.code),
            &SessionCtx::default(),
            &state,
            Some(locale.code()),
        );
    }
    match state
        .backend
        .login(&user_name, &password, client_ip(&headers).as_deref())
        .await
    {
        Ok(session_value) => {
            let session = SessionCtx::from_session(&state, session_value);
            let target = retorno.unwrap_or_else(|| localized_path(locale, &Page::Account));
            redirect(&target, &session, &state, Some(locale.code()))
        }
        Err(error) => redirect(
            &error_location(&error.code),
            &SessionCtx::default(),
            &state,
            Some(locale.code()),
        ),
    }
}

pub(super) async fn action_logout(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if !same_origin_ok(&state, &headers) {
        return forbidden();
    }
    let locale = request_locale(&headers);
    if let Some(refresh) = cookie_value(&headers, session::REFRESH_COOKIE) {
        state.backend.logout(&refresh).await;
    }
    let mut session = SessionCtx::default();
    session.clear(&state);
    redirect(
        &localized_path(locale, &Page::Login),
        &session,
        &state,
        Some(locale.code()),
    )
}

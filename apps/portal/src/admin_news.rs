use super::*;

pub(super) async fn action_admin_news_create(
    State(state): State<AppState>,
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
    let news_locale = form
        .get("locale")
        .and_then(|value| Locale::from_code(value))
        .unwrap_or(locale);
    let article = json!({
        "locale": news_locale.code(),
        "category": form.get("category").cloned().unwrap_or_default().trim(),
        "title": form.get("title").cloned().unwrap_or_default().trim(),
        "body": form.get("body").cloned().unwrap_or_default(),
        "scene": form.get("scene").cloned().unwrap_or_else(|| "solmar".into()),
    });
    match state.backend.admin_publish_news(&access, &article).await {
        Ok(()) => admin_redirect(
            &state,
            &session,
            locale,
            &[
                ("newsLocale", news_locale.code().into()),
                ("ok", "newsSaved".into()),
            ],
            "#news-editor",
        ),
        Err(error) => admin_redirect(
            &state,
            &session,
            locale,
            &[
                ("newsLocale", news_locale.code().into()),
                ("erro", error.code),
            ],
            "#news-editor",
        ),
    }
}

pub(super) async fn action_admin_news_update(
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
    let news_locale = form
        .get("locale")
        .and_then(|value| Locale::from_code(value))
        .unwrap_or(locale);
    let article = json!({
        "locale": news_locale.code(),
        "category": form.get("category").cloned().unwrap_or_default().trim(),
        "title": form.get("title").cloned().unwrap_or_default().trim(),
        "body": form.get("body").cloned().unwrap_or_default(),
        "scene": form.get("scene").cloned().unwrap_or_else(|| "solmar".into()),
    });
    match state.backend.admin_edit_news(&access, &id, &article).await {
        Ok(()) => admin_redirect(
            &state,
            &session,
            locale,
            &[
                ("newsLocale", news_locale.code().into()),
                ("ok", "newsSaved".into()),
            ],
            "#news-editor",
        ),
        Err(error) => admin_redirect(
            &state,
            &session,
            locale,
            &[
                ("newsLocale", news_locale.code().into()),
                ("erro", error.code),
            ],
            "#news-editor",
        ),
    }
}

pub(super) async fn action_admin_news_delete(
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
    let news_locale = form
        .get("newsLocale")
        .and_then(|value| Locale::from_code(value))
        .unwrap_or(locale);
    match state.backend.admin_delete_news(&access, &id).await {
        Ok(()) => admin_redirect(
            &state,
            &session,
            locale,
            &[
                ("newsLocale", news_locale.code().into()),
                ("ok", "newsRemoved".into()),
            ],
            "#news-editor",
        ),
        Err(error) => admin_redirect(
            &state,
            &session,
            locale,
            &[
                ("newsLocale", news_locale.code().into()),
                ("erro", error.code),
            ],
            "#news-editor",
        ),
    }
}

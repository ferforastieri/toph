use super::*;

pub(super) async fn action_admin_realm_create(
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
    let name = form
        .get("name")
        .map(|value| value.trim().to_string())
        .unwrap_or_default();
    let region = form
        .get("region")
        .map(|value| value.trim().to_string())
        .unwrap_or_default();
    match state
        .backend
        .admin_create_realm(&access, &name, &region)
        .await
    {
        Ok(()) => admin_redirect(
            &state,
            &session,
            locale,
            &[("ok", "realmCreated".into())],
            "#reinos",
        ),
        Err(error) if error.code.contains("realm") || error.code.contains("server") => {
            admin_redirect(
                &state,
                &session,
                locale,
                &[("erro", "realmError".into())],
                "#reinos",
            )
        }
        Err(error) => admin_redirect(&state, &session, locale, &[("erro", error.code)], "#reinos"),
    }
}

pub(super) async fn action_admin_realm_maintenance(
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
    let enabled = form
        .get("enabled")
        .map(|value| value == "true")
        .unwrap_or(false);
    let message = form
        .get("message")
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    match state
        .backend
        .admin_maintenance(&access, &id, enabled, message.as_deref())
        .await
    {
        Ok(()) => admin_redirect(
            &state,
            &session,
            locale,
            &[("ok", "maintenanceSaved".into())],
            "#reinos",
        ),
        Err(error) => admin_redirect(&state, &session, locale, &[("erro", error.code)], "#reinos"),
    }
}

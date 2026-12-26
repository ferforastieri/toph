use super::*;

pub(super) async fn handle_account_page(
    state: &AppState,
    ctx: &ViewCtx,
    session: &SessionCtx,
    query: &HashMap<String, String>,
) -> Response {
    let locale = ctx.locale;
    let Some(account) = session.account.clone() else {
        return login_redirect_locale(
            state,
            locale,
            session,
            &localized_path(locale, &Page::Account),
        );
    };
    let Some(access) = session.access() else {
        return login_redirect_locale(
            state,
            locale,
            session,
            &localized_path(locale, &Page::Account),
        );
    };
    let (characters_res, servers_res, release_res) = tokio::join!(
        state.backend.characters(access),
        state.backend.game_servers(),
        state.backend.latest_release()
    );
    let characters = match characters_res {
        Ok(characters) => characters,
        Err(error) if error.status == 401 => {
            return redirect(
                &format!(
                    "{}?retorno={}",
                    localized_path(locale, &Page::Login),
                    urlencoding::encode(&localized_path(locale, &Page::Account))
                ),
                session,
                state,
                Some(locale.code()),
            );
        }
        Err(_) => {
            return message_page(
                ctx,
                state,
                "Metadata.clientTitle",
                "Auth.errors.service_unavailable",
                &localized_path(locale, &Page::Account),
            );
        }
    };
    let servers = servers_res.unwrap_or_default();
    let release = release_res.ok();
    let selected_id = query.get("char").cloned();
    let creating = query.contains_key("novo");
    let class_choice = query.get("classe").cloned();
    let mut message = None;
    if let Some(code) = query.get("erro") {
        let key = format!("Characters.errors.{code}");
        let text = if MESSAGES.has(locale, &key) {
            MESSAGES.t(locale, &key)
        } else {
            MESSAGES.t(locale, "Characters.errors.fallback")
        };
        message = Some(("error".to_string(), text));
    } else if let Some(code) = query.get("ok") {
        let key = match code.as_str() {
            "created" => Some("Characters.created"),
            "deletionScheduled" => Some("Characters.deletionScheduled"),
            "deletionCancelled" => Some("Characters.deletionCancelled"),
            _ => None,
        };
        if let Some(key) = key {
            message = Some(("success".to_string(), MESSAGES.t(locale, key)));
        }
    }
    let data = AccountView {
        account,
        characters,
        servers,
        release,
        selected_id,
        creating,
        class_choice,
        message,
    };
    let seo = public_seo(
        state,
        ctx,
        &MESSAGES.t(locale, "Metadata.clientTitle"),
        &MESSAGES.t(locale, "Metadata.clientDescription"),
        false,
    );
    render_document(state, ctx, seo, account_page(ctx, &data))
}

pub(super) async fn action_create_character(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    if !same_origin_ok(&state, &headers) {
        return forbidden();
    }
    let locale = request_locale(&headers);
    let session = load_session(&state, &headers).await;
    let account_path = localized_path(locale, &Page::Account);
    let (Some(_account), Some(access)) = (session.account.as_ref(), session.access()) else {
        return login_redirect(&state, &headers, &session, &account_path);
    };
    let name = form
        .get("name")
        .map(|value| value.trim().to_string())
        .unwrap_or_default();
    let archetype = form
        .get("archetype")
        .cloned()
        .unwrap_or_else(|| "warrior".into());
    let gender = form.get("gender").cloned().unwrap_or_else(|| "male".into());
    match state
        .backend
        .create_character(access, &name, &archetype, &gender)
        .await
    {
        Ok(character) => redirect(
            &format!(
                "{account_path}?char={}&ok=created",
                urlencoding::encode(&character.id)
            ),
            &session,
            &state,
            Some(locale.code()),
        ),
        Err(error) => redirect(
            &format!(
                "{account_path}?novo=1&classe={}&erro={}",
                urlencoding::encode(&archetype),
                urlencoding::encode(&error.code)
            ),
            &session,
            &state,
            Some(locale.code()),
        ),
    }
}

pub(super) async fn action_delete_character(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    if !same_origin_ok(&state, &headers) {
        return forbidden();
    }
    let locale = request_locale(&headers);
    let session = load_session(&state, &headers).await;
    let account_path = localized_path(locale, &Page::Account);
    let (Some(_account), Some(access)) = (session.account.as_ref(), session.access()) else {
        return login_redirect(&state, &headers, &session, &account_path);
    };
    let confirmation = form
        .get("confirmation")
        .map(|value| value.trim().to_string())
        .unwrap_or_default();
    let characters = match state.backend.characters(access).await {
        Ok(characters) => characters,
        Err(error) => {
            return redirect(
                &format!("{account_path}?erro={}", urlencoding::encode(&error.code)),
                &session,
                &state,
                Some(locale.code()),
            );
        }
    };
    let Some(character) = characters.iter().find(|item| item.id == id) else {
        return redirect(
            &format!("{account_path}?erro=invalid_character_name"),
            &session,
            &state,
            Some(locale.code()),
        );
    };
    if character.name != confirmation {
        return redirect(
            &format!(
                "{account_path}?char={}&erro=character_confirmation_invalid",
                urlencoding::encode(&id)
            ),
            &session,
            &state,
            Some(locale.code()),
        );
    }
    match state.backend.delete_character(access, &id).await {
        Ok(()) => redirect(
            &format!(
                "{account_path}?char={}&ok=deletionScheduled",
                urlencoding::encode(&id)
            ),
            &session,
            &state,
            Some(locale.code()),
        ),
        Err(error) => redirect(
            &format!(
                "{account_path}?char={}&erro={}",
                urlencoding::encode(&id),
                urlencoding::encode(&error.code)
            ),
            &session,
            &state,
            Some(locale.code()),
        ),
    }
}

pub(super) async fn action_restore_character(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Response {
    if !same_origin_ok(&state, &headers) {
        return forbidden();
    }
    let locale = request_locale(&headers);
    let session = load_session(&state, &headers).await;
    let account_path = localized_path(locale, &Page::Account);
    let (Some(_account), Some(access)) = (session.account.as_ref(), session.access()) else {
        return login_redirect(&state, &headers, &session, &account_path);
    };
    match state.backend.restore_character(access, &id).await {
        Ok(()) => redirect(
            &format!(
                "{account_path}?char={}&ok=deletionCancelled",
                urlencoding::encode(&id)
            ),
            &session,
            &state,
            Some(locale.code()),
        ),
        Err(error) => redirect(
            &format!(
                "{account_path}?char={}&erro={}",
                urlencoding::encode(&id),
                urlencoding::encode(&error.code)
            ),
            &session,
            &state,
            Some(locale.code()),
        ),
    }
}

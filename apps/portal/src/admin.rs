use super::*;

pub(super) async fn handle_admin_page(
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
            &localized_path(locale, &Page::Admin),
        );
    };
    if !account.is_admin() {
        return redirect(
            &localized_path(locale, &Page::Account),
            session,
            state,
            Some(locale.code()),
        );
    }
    let Some(access) = session.access() else {
        return login_redirect_locale(
            state,
            locale,
            session,
            &localized_path(locale, &Page::Admin),
        );
    };
    let account_query = query.get("q").cloned().unwrap_or_default();
    let account_page = query
        .get("pagina")
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(1)
        .max(1);
    let selected_account = query
        .get("conta")
        .and_then(|value| value.parse::<i64>().ok());
    let balance_class = query
        .get("balanceClass")
        .cloned()
        .unwrap_or_else(|| "warrior".into());
    let news_locale = query
        .get("newsLocale")
        .and_then(|value| Locale::from_code(value))
        .unwrap_or(locale);
    let edit_news_id = query.get("editNews").cloned();

    let overview_fut = state.backend.admin_overview(access);
    let accounts_fut = state
        .backend
        .admin_accounts(access, &account_query, account_page);
    let audit_fut = state.backend.admin_audit(access);
    let servers_fut = state.backend.game_servers();
    let balance_fut = state.backend.admin_balance(access);
    let news_fut = state.backend.news(news_locale.code(), 1);
    let selected_chars_fut = async {
        match selected_account {
            Some(account_id) => Some(state.backend.admin_characters(access, account_id).await),
            None => None,
        }
    };
    let (
        overview_res,
        accounts_res,
        audit_res,
        servers_res,
        balance_res,
        news_res,
        selected_chars_res,
    ) = tokio::join!(
        overview_fut,
        accounts_fut,
        audit_fut,
        servers_fut,
        balance_fut,
        news_fut,
        selected_chars_fut
    );
    let overview = overview_res.ok();
    let accounts = accounts_res.ok();
    let audit = audit_res.ok();
    let servers = servers_res.unwrap_or_default();
    let balance = balance_res.ok();
    let news = news_res.ok();
    let selected_characters = selected_chars_res.and_then(|result| result.ok());
    let editing_news = edit_news_id.and_then(|id| {
        news.as_ref()
            .and_then(|page| page.items.iter().find(|item| item.id == id).cloned())
    });

    let mut message = None;
    if let Some(code) = query.get("erro") {
        let text = admin_message(locale, code, true);
        message = Some(("error".to_string(), text));
    } else if let Some(code) = query.get("ok") {
        let text = admin_message(locale, code, false);
        message = Some(("success".to_string(), text));
    }

    let data = AdminView {
        account,
        overview,
        accounts,
        account_query,
        account_page,
        selected_account,
        selected_characters,
        audit,
        servers,
        balance,
        balance_class,
        news_locale,
        news,
        editing_news,
        message,
    };
    let seo = public_seo(
        state,
        ctx,
        &MESSAGES.t(locale, "Metadata.adminTitle"),
        &MESSAGES.t(locale, "Metadata.adminDescription"),
        false,
    );
    render_document(state, ctx, seo, admin_page(ctx, &data))
}

pub(super) fn admin_message(locale: Locale, code: &str, error: bool) -> String {
    let custom_key = if error {
        match code {
            "conflict" => Some("Balance.conflict"),
            "service_unavailable" => Some("Auth.errors.service_unavailable"),
            "session_expired" => Some("Auth.errors.session_expired"),
            _ => None,
        }
    } else {
        match code {
            "newsSaved" => Some("News.saved"),
            "newsRemoved" => Some("News.removed"),
            "realmCreated" => Some("Admin.realmCreated"),
            "balanceSaved" => Some("Admin.balanceSaved"),
            "maintenanceSaved" => Some("Admin.maintenanceSaved"),
            "accountSuspended" => Some("Admin.accountSuspended"),
            "accountRestored" => Some("Admin.accountRestored"),
            "characterScheduled" => Some("Admin.characterScheduled"),
            "characterRestored" => Some("Admin.characterRestored"),
            _ => None,
        }
    };
    match custom_key {
        Some(key) if MESSAGES.has(locale, key) => MESSAGES.t(locale, key),
        _ if error => MESSAGES.t(locale, "Admin.actionError"),
        _ => MESSAGES.t(locale, "Admin.actionDone"),
    }
}

pub(super) async fn require_admin(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<(SessionCtx, String, Locale), Response> {
    let locale = request_locale(headers);
    let session = load_session(state, headers).await;
    let admin_path = localized_path(locale, &Page::Admin);
    let Some(account) = session.account.as_ref() else {
        let location = format!(
            "{}?retorno={}",
            localized_path(locale, &Page::Login),
            urlencoding::encode(&admin_path)
        );
        return Err(redirect(&location, &session, state, Some(locale.code())));
    };
    if !account.is_admin() {
        return Err(redirect(
            &localized_path(locale, &Page::Account),
            &session,
            state,
            Some(locale.code()),
        ));
    }
    let Some(access) = session.access().map(|value| value.to_string()) else {
        return Err(redirect(
            &localized_path(locale, &Page::Login),
            &session,
            state,
            Some(locale.code()),
        ));
    };
    Ok((session, access, locale))
}

pub(super) fn admin_redirect(
    state: &AppState,
    session: &SessionCtx,
    locale: Locale,
    params: &[(&str, String)],
    anchor: &str,
) -> Response {
    let mut query = params
        .iter()
        .map(|(key, value)| format!("{}={}", key, urlencoding::encode(value)))
        .collect::<Vec<_>>()
        .join("&");
    let path = localized_path(locale, &Page::Admin);
    if !query.is_empty() {
        query.insert(0, '?');
    }
    redirect(
        &format!("{path}{query}{anchor}"),
        session,
        state,
        Some(locale.code()),
    )
}

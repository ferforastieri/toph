use super::*;

pub(super) async fn handle_play_page(
    state: &AppState,
    ctx: &ViewCtx,
    session: &SessionCtx,
    query: &HashMap<String, String>,
) -> Response {
    let locale = ctx.locale;
    let retorno = match (query.get("character"), query.get("server")) {
        (Some(character), Some(server)) => format!(
            "{}?character={}&server={}",
            localized_path(locale, &Page::Play),
            urlencoding::encode(character),
            urlencoding::encode(server)
        ),
        _ => localized_path(locale, &Page::Play),
    };
    let (Some(account), Some(access)) = (session.account.clone(), session.access()) else {
        let mut location = format!(
            "{}?retorno={}",
            localized_path(locale, &Page::Login),
            urlencoding::encode(&retorno)
        );
        if query.get("character").is_none() || query.get("server").is_none() {
            location = format!(
                "{}?retorno={}",
                localized_path(locale, &Page::Login),
                urlencoding::encode(&localized_path(locale, &Page::Account))
            );
        }
        return redirect(&location, session, state, Some(locale.code()));
    };
    let (Some(character_id), Some(server_id)) = (query.get("character"), query.get("server"))
    else {
        return redirect(
            &localized_path(locale, &Page::Account),
            session,
            state,
            Some(locale.code()),
        );
    };
    let characters = match state.backend.characters(access).await {
        Ok(characters) => characters,
        Err(error) if error.status == 401 => {
            return login_redirect(
                state,
                &HeaderMap::new(),
                session,
                &localized_path(locale, &Page::Account),
            );
        }
        Err(_) => {
            let seo = public_seo(
                state,
                ctx,
                "Solmar",
                &MESSAGES.t(locale, "Play.error"),
                false,
            );
            return render_document(
                state,
                ctx,
                seo,
                play_error_page(ctx, MESSAGES.t(locale, "Play.error")),
            );
        }
    };
    let Some(character) = characters.into_iter().find(|item| &item.id == character_id) else {
        return redirect(
            &localized_path(locale, &Page::Account),
            session,
            state,
            Some(locale.code()),
        );
    };
    if character.deletion_scheduled_at.is_some() {
        return redirect(
            &localized_path(locale, &Page::Account),
            session,
            state,
            Some(locale.code()),
        );
    }
    let ticket = match state.backend.game_ticket(access, server_id).await {
        Ok(ticket) => ticket,
        Err(error) => {
            let text = if error.code.contains("maintenance") || error.code.contains("unavailable") {
                MESSAGES.t(locale, "Realms.maintenance")
            } else if error.code == "session_expired" || error.status == 401 {
                return login_redirect_locale(
                    state,
                    locale,
                    session,
                    &localized_path(locale, &Page::Account),
                );
            } else {
                MESSAGES.t(locale, "Play.error")
            };
            let seo = public_seo(
                state,
                ctx,
                "Solmar",
                &MESSAGES.t(locale, "Play.error"),
                false,
            );
            return render_document(state, ctx, seo, play_error_page(ctx, text));
        }
    };
    let endpoint = ticket.server.login_endpoint.clone();
    let local_ws = endpoint.starts_with("ws://localhost")
        || endpoint.starts_with("ws://127.0.0.1")
        || endpoint.starts_with("ws://[::1]");
    if !(endpoint.starts_with("wss://") || local_ws) {
        let seo = public_seo(
            state,
            ctx,
            "Solmar",
            &MESSAGES.t(locale, "Play.error"),
            false,
        );
        return render_document(
            state,
            ctx,
            seo,
            play_error_page(ctx, MESSAGES.t(locale, "Play.error")),
        );
    }
    let boot = play_boot(ctx, &ticket, &character);
    let seo = public_seo(
        state,
        ctx,
        "Solmar",
        &MESSAGES.t(locale, "Play.error"),
        false,
    );
    render_document(state, ctx, seo, play_page(ctx, &boot, &account))
}

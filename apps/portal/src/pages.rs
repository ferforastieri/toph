use super::*;

// ---------------------------------------------------------------------------
// Page routing
// ---------------------------------------------------------------------------

pub(super) async fn page_at_root(
    State(state): State<AppState>,
    Path(locale): Path<String>,
    headers: HeaderMap,
    uri: Uri,
) -> Response {
    handle_page(state, locale, String::new(), headers, uri).await
}

pub(super) async fn page_dispatch(
    State(state): State<AppState>,
    Path((locale, rest)): Path<(String, String)>,
    headers: HeaderMap,
    uri: Uri,
) -> Response {
    handle_page(state, locale, rest, headers, uri).await
}

pub(super) fn not_found_with_session(state: &AppState, locale: Locale) -> Response {
    let ctx = ViewCtx {
        locale,
        page: Page::Home,
        account: None,
        path: localized_path(locale, &Page::Home),
    };
    let _ = state;
    not_found_page(Some(&ctx))
}

pub(super) async fn handle_page(
    state: AppState,
    locale_code: String,
    rest: String,
    headers: HeaderMap,
    uri: Uri,
) -> Response {
    let Some(locale) = Locale::from_code(&locale_code) else {
        return not_found_page(None);
    };
    let Some(page) = crate::i18n::parse_page(locale, &rest) else {
        return not_found_with_session(&state, locale);
    };
    let session = load_session(&state, &headers).await;
    if session.backend_unavailable && session.account.is_none() {
        // Allow public pages to still render with degraded data; private pages handle this below.
    }
    let query = view::query_map(uri.query());
    let ctx = ViewCtx {
        locale,
        page: page.clone(),
        account: session.account.clone(),
        path: localized_path(locale, &page),
    };
    let mut response = match &page {
        Page::Home => {
            let news_page = query
                .get("noticias")
                .and_then(|value| value.parse::<u32>().ok())
                .unwrap_or(1)
                .max(1);
            let class_id = query
                .get("classe")
                .map(|value| {
                    class_id_for_any_slug(value).unwrap_or_else(|| {
                        if CLASS_IDS.contains(&value.as_str()) {
                            value.as_str()
                        } else {
                            "warrior"
                        }
                    })
                })
                .unwrap_or("warrior");
            let level = query
                .get("nivel")
                .and_then(|value| value.parse::<i64>().ok())
                .unwrap_or(110)
                .clamp(0, 110);
            let news = state.backend.news(locale.code(), news_page).await;
            let seo = public_seo(
                &state,
                &ctx,
                &MESSAGES.t(locale, "Metadata.homeTitle"),
                &MESSAGES.t(locale, "Metadata.siteDescription"),
                true,
            );
            let body = home_page(&ctx, news, news_page, class_id, level);
            render_document(&state, &ctx, seo, body)
        }
        Page::Game => {
            let seo = public_seo(
                &state,
                &ctx,
                &MESSAGES.t(locale, "Metadata.gameTitle"),
                &MESSAGES.t(locale, "Metadata.gameDescription"),
                true,
            );
            render_document(&state, &ctx, seo, game_page(&ctx))
        }
        Page::Characters => {
            let selected = query
                .get("classe")
                .map(|value| {
                    if CLASS_IDS.contains(&value.as_str()) {
                        value.as_str()
                    } else {
                        class_id_for_any_slug(value).unwrap_or("warrior")
                    }
                })
                .unwrap_or("warrior");
            let seo = public_seo(
                &state,
                &ctx,
                &MESSAGES.t(locale, "Metadata.charactersPageTitle"),
                &MESSAGES.t(locale, "Metadata.charactersPageDescription"),
                true,
            );
            render_document(&state, &ctx, seo, characters_page(&ctx, selected))
        }
        Page::Skills => {
            let seo = public_seo(
                &state,
                &ctx,
                &MESSAGES.t(locale, "Metadata.skillsPageTitle"),
                &MESSAGES.t(locale, "Metadata.skillsPageDescription"),
                true,
            );
            render_document(&state, &ctx, seo, skills_page(&ctx))
        }
        Page::Class(slug) => {
            let Some(class_id) = class_id_for_slug(locale, slug) else {
                return not_found_page(Some(&ctx));
            };
            let level = query
                .get("nivel")
                .and_then(|value| value.parse::<i64>().ok())
                .unwrap_or(110)
                .clamp(0, 110);
            let name = MESSAGES.t(locale, &format!("Classes.items.{class_id}.name"));
            let epithet = MESSAGES.t(locale, &format!("Classes.items.{class_id}.epithet"));
            let summary = MESSAGES.t(locale, &format!("Classes.items.{class_id}.summary"));
            let title = MESSAGES.tf(locale, "Metadata.classTitle", &[("name", &name)]);
            let description = MESSAGES.tf(
                locale,
                "Metadata.classDescription",
                &[
                    ("name", &name),
                    ("epithet", &epithet),
                    ("summary", &summary),
                ],
            );
            let seo = public_seo(&state, &ctx, &title, &description, true);
            render_document(&state, &ctx, seo, class_page(&ctx, class_id, level))
        }
        Page::Realms => {
            let servers = state.backend.game_servers().await;
            let seo = public_seo(
                &state,
                &ctx,
                &MESSAGES.t(locale, "Metadata.realmsTitle"),
                &MESSAGES.t(locale, "Metadata.realmsDescription"),
                true,
            );
            render_document(&state, &ctx, seo, realms_page(&ctx, servers))
        }
        Page::Download => {
            let release = state.backend.latest_release().await.ok();
            let seo = public_seo(
                &state,
                &ctx,
                &MESSAGES.t(locale, "Metadata.downloadTitle"),
                &MESSAGES.t(locale, "Metadata.downloadDescription"),
                true,
            );
            render_document(&state, &ctx, seo, download_page(&ctx, release))
        }
        Page::Community => {
            let seo = public_seo(
                &state,
                &ctx,
                &MESSAGES.t(locale, "Metadata.communityTitle"),
                &MESSAGES.t(locale, "Metadata.communityDescription"),
                false,
            );
            render_document(&state, &ctx, seo, community_page(&ctx))
        }
        Page::Trade | Page::Shop => {
            let shop = matches!(page, Page::Shop);
            let (title, description) = if shop {
                (
                    MESSAGES.t(locale, "Metadata.shopTitle"),
                    MESSAGES.t(locale, "Metadata.shopDescription"),
                )
            } else {
                (
                    MESSAGES.t(locale, "Metadata.tradeTitle"),
                    MESSAGES.t(locale, "Metadata.tradeDescription"),
                )
            };
            let seo = public_seo(&state, &ctx, &title, &description, false);
            render_document(&state, &ctx, seo, commerce_page(&ctx, shop))
        }
        Page::Offline => {
            let seo = public_seo(
                &state,
                &ctx,
                &MESSAGES.t(locale, "Metadata.offlineTitle"),
                &MESSAGES.t(locale, "Metadata.offlineDescription"),
                false,
            );
            render_document(&state, &ctx, seo, offline_page(&ctx))
        }
        Page::Login | Page::Register => {
            if session.account.is_some() {
                redirect(
                    &localized_path(locale, &Page::Account),
                    &session,
                    &state,
                    Some(locale.code()),
                )
            } else {
                let registering = matches!(page, Page::Register);
                let fallback_error = if session.backend_unavailable {
                    Some("service_unavailable")
                } else {
                    None
                };
                let error = query
                    .get("erro")
                    .map(|value| value.as_str())
                    .or(fallback_error);
                let retry_after = query
                    .get("retryAfter")
                    .and_then(|value| value.parse::<u64>().ok());
                let user_name = query.get("user").map(|value| value.as_str()).unwrap_or("");
                let retorno = safe_retorno(query.get("retorno"));
                let (title, description) = if registering {
                    (
                        MESSAGES.t(locale, "Metadata.registerTitle"),
                        MESSAGES.t(locale, "Metadata.registerDescription"),
                    )
                } else {
                    (
                        MESSAGES.t(locale, "Metadata.loginTitle"),
                        MESSAGES.t(locale, "Metadata.loginDescription"),
                    )
                };
                let seo = public_seo(&state, &ctx, &title, &description, false);
                let body = auth_page(
                    &ctx,
                    registering,
                    error,
                    retry_after,
                    user_name,
                    state.turnstile_site_key.as_deref(),
                    state.is_production(),
                    retorno.as_deref(),
                );
                render_document(&state, &ctx, seo, body)
            }
        }
        Page::Account => handle_account_page(&state, &ctx, &session, &query).await,
        Page::Play => handle_play_page(&state, &ctx, &session, &query).await,
        Page::Admin => handle_admin_page(&state, &ctx, &session, &query).await,
    };
    response = append_cookies(response, &session.set_cookies);
    append_cookies(
        response,
        &[locale_cookie(locale.code(), state.secure_cookies)],
    )
}

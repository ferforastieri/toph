#![recursion_limit = "1024"]

pub mod api;
pub mod i18n;
pub mod session;
pub mod state;
pub mod view;

use std::collections::HashMap;
use std::sync::LazyLock;

use axum::Router;
use axum::extract::{DefaultBodyLimit, Form, Path, Request, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, Uri, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Json, Response};
use axum::routing::{get, post};
use leptos::prelude::*;
use serde_json::{Value, json};
use tower_http::services::{ServeDir, ServeFile};

use crate::api::{BALANCE_STAT_KEYS, StatsMap};
use crate::i18n::{
    CLASS_IDS, Locale, Messages, Page, class_id_for_any_slug, class_id_for_slug, localized_path,
};
use crate::session::{
    LOCALE_COOKIE, SessionCtx, append_cookies, cookie_value, load_session, locale_cookie, redirect,
    simple_redirect,
};
use crate::state::AppState;
use crate::view::account::{AccountView, account_page};
use crate::view::admin::{AdminView, admin_page};
use crate::view::auth::auth_page;
use crate::view::home::home_page;
use crate::view::pages::{
    characters_page, class_page, commerce_page, community_page, download_page, game_page,
    offline_page, realms_page, skills_page,
};
use crate::view::play::{play_boot, play_error_page, play_page};
use crate::view::{
    ViewCtx, not_found_page, portal_intro, portal_page, public_seo, render_document,
};

pub static MESSAGES: LazyLock<Messages> = LazyLock::new(Messages::load);

pub fn build_app(state: AppState) -> Router {
    let public = state.public_dir.clone();
    Router::new()
        .route("/health/live", get(health_live))
        .route("/api/health", get(api_health))
        .route("/api/game-servers", get(api_game_servers))
        .route("/api/game-tickets", post(api_game_tickets))
        .route("/api/account", get(api_account))
        .route("/api/news", get(api_news))
        .route("/api/releases/latest", get(api_release_latest))
        .route("/manifest.webmanifest", get(manifest))
        .route("/robots.txt", get(robots))
        .route("/sitemap.xml", get(sitemap))
        .route("/favicon.ico", get(favicon))
        .route("/", get(root_redirect))
        .route("/actions/login", post(action_login))
        .route("/actions/register", post(action_register))
        .route("/actions/logout", post(action_logout))
        .route("/actions/characters", post(action_create_character))
        .route(
            "/actions/characters/{id}/delete",
            post(action_delete_character),
        )
        .route(
            "/actions/characters/{id}/restore",
            post(action_restore_character),
        )
        .route("/actions/admin/news", post(action_admin_news_create))
        .route("/actions/admin/news/{id}", post(action_admin_news_update))
        .route(
            "/actions/admin/news/{id}/delete",
            post(action_admin_news_delete),
        )
        .route("/actions/admin/realms", post(action_admin_realm_create))
        .route(
            "/actions/admin/realms/{id}/maintenance",
            post(action_admin_realm_maintenance),
        )
        .route(
            "/actions/admin/accounts/{id}/suspend",
            post(action_admin_account_suspend),
        )
        .route(
            "/actions/admin/accounts/{id}/restore",
            post(action_admin_account_restore),
        )
        .route(
            "/actions/admin/accounts/{id}/characters/{cid}/delete",
            post(action_admin_character_delete),
        )
        .route(
            "/actions/admin/accounts/{id}/characters/{cid}/restore",
            post(action_admin_character_restore),
        )
        .route("/actions/admin/balance/{class}", post(action_admin_balance))
        .route("/{locale}", get(page_at_root))
        .route("/{locale}/{*rest}", get(page_dispatch))
        .nest_service("/fonts", ServeDir::new(public.join("fonts")))
        .nest_service("/icons", ServeDir::new(public.join("icons")))
        .nest_service("/media", ServeDir::new(public.join("media")))
        .nest_service("/game", ServeDir::new(public.join("game")))
        .route_service("/site.css", ServeFile::new(public.join("site.css")))
        .route_service("/site.js", ServeFile::new(public.join("site.js")))
        .route_service("/sw.js", ServeFile::new(public.join("sw.js")))
        .layer(DefaultBodyLimit::max(64 * 1024))
        .layer(middleware::from_fn(security_headers))
        .with_state(state)
}

async fn security_headers(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    headers.insert(
        "x-content-type-options",
        HeaderValue::from_static("nosniff"),
    );
    headers.insert("x-frame-options", HeaderValue::from_static("DENY"));
    headers.insert(
        "referrer-policy",
        HeaderValue::from_static("strict-origin-when-cross-origin"),
    );
    headers.insert(
        "permissions-policy",
        HeaderValue::from_static("camera=(), geolocation=(), microphone=()"),
    );
    response
}

// ---------------------------------------------------------------------------
// Basic endpoints and metadata
// ---------------------------------------------------------------------------

async fn health_live() -> Json<Value> {
    Json(json!({ "status": "alive" }))
}

async fn api_health() -> Json<Value> {
    Json(json!({ "service": "toph-portal", "status": "healthy" }))
}

async fn favicon() -> Response {
    simple_redirect("/icons/tab-48.png")
}

async fn root_redirect(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let locale = request_locale(&headers);
    let mut response = simple_redirect(&localized_path(locale, &Page::Home));
    response = append_cookies(
        response,
        &[locale_cookie(locale.code(), state.secure_cookies)],
    );
    response
}

fn request_locale(headers: &HeaderMap) -> Locale {
    cookie_value(headers, LOCALE_COOKIE)
        .and_then(|value| Locale::from_code(&value))
        .or_else(|| {
            headers
                .get(header::ACCEPT_LANGUAGE)
                .and_then(|value| value.to_str().ok())
                .map(Locale::from_accept_language)
        })
        .unwrap_or(Locale::Pt)
}

fn client_ip(headers: &HeaderMap) -> Option<String> {
    headers
        .get("cf-connecting-ip")
        .and_then(|value| value.to_str().ok())
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn same_origin_ok(state: &AppState, headers: &HeaderMap) -> bool {
    if headers
        .get("sec-fetch-site")
        .and_then(|value| value.to_str().ok())
        == Some("cross-site")
    {
        return false;
    }
    let Some(origin) = headers
        .get(header::ORIGIN)
        .and_then(|value| value.to_str().ok())
    else {
        return true;
    };
    let origin_host = origin
        .split_once("://")
        .map(|(_, rest)| rest)
        .unwrap_or(origin)
        .split('/')
        .next()
        .unwrap_or("");
    let expected_host = headers
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
        .map(|value| value.to_string())
        .unwrap_or_else(|| {
            state
                .site_url
                .split_once("://")
                .map(|(_, rest)| rest.to_string())
                .unwrap_or_default()
        });
    origin_host.eq_ignore_ascii_case(&expected_host)
}

fn safe_retorno(value: Option<&String>) -> Option<String> {
    value
        .filter(|target| {
            target.starts_with('/')
                && !target.starts_with("//")
                && !target.contains('\r')
                && !target.contains('\n')
                && !target.contains('\\')
        })
        .cloned()
}

fn forbidden() -> Response {
    (StatusCode::FORBIDDEN, "invalid_request").into_response()
}

async fn manifest() -> Response {
    let value = json!({
        "id": "/",
        "name": "Toph - Portal oficial",
        "short_name": "Toph",
        "description": "Portal oficial de Toph, um MMORPG de fantasia. Conheça as classes e os reinos, crie sua conta e acompanhe o desenvolvimento.",
        "start_url": "/",
        "scope": "/",
        "display": "standalone",
        "background_color": "#041d19",
        "theme_color": "#041d19",
        "orientation": "any",
        "lang": "pt-BR",
        "categories": ["games", "entertainment"],
        "icons": [
            { "src": "/media/branding/seal.svg", "sizes": "any", "type": "image/svg+xml", "purpose": "any" },
            { "src": "/icons/app-192.png", "sizes": "192x192", "type": "image/png", "purpose": "any" },
            { "src": "/icons/app-512.png", "sizes": "512x512", "type": "image/png", "purpose": "any" },
            { "src": "/icons/safe-512.png", "sizes": "512x512", "type": "image/png", "purpose": "maskable" }
        ],
        "shortcuts": [
            { "name": "Minha conta", "short_name": "Conta", "url": "/pt/conta", "icons": [{ "src": "/icons/app-192.png", "sizes": "192x192" }] },
            { "name": "Reinos", "short_name": "Reinos", "url": "/pt/reinos", "icons": [{ "src": "/icons/app-192.png", "sizes": "192x192" }] },
            { "name": "Administração", "short_name": "Admin", "url": "/pt/administracao", "icons": [{ "src": "/icons/app-192.png", "sizes": "192x192" }] }
        ]
    });
    let mut response = Json(value).into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/manifest+json"),
    );
    response
}

async fn robots(State(state): State<AppState>) -> Response {
    let host = state.site_url.clone();
    let body = format!(
        "User-agent: *\nAllow: /\nDisallow: /api/\n\nSitemap: {host}/sitemap.xml\nHost: {host}\n"
    );
    text_response(body, "text/plain; charset=utf-8")
}

async fn sitemap(State(state): State<AppState>) -> Response {
    let mut urls = Vec::new();
    for locale in Locale::ALL {
        for page in [
            Page::Home,
            Page::Game,
            Page::Characters,
            Page::Skills,
            Page::Realms,
            Page::Download,
        ] {
            urls.push(format!(
                "{}{}",
                state.site_url,
                localized_path(locale, &page)
            ));
        }
        for id in CLASS_IDS {
            let page = Page::Class(crate::i18n::class_slug(locale, id).to_string());
            urls.push(format!(
                "{}{}",
                state.site_url,
                localized_path(locale, &page)
            ));
        }
    }
    let mut body = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for url in urls {
        body.push_str(&format!("  <url><loc>{url}</loc></url>\n"));
    }
    body.push_str("</urlset>\n");
    text_response(body, "application/xml; charset=utf-8")
}

fn text_response(body: String, content_type: &'static str) -> Response {
    let mut response = body.into_response();
    response
        .headers_mut()
        .insert(header::CONTENT_TYPE, HeaderValue::from_static(content_type));
    response
}

// ---------------------------------------------------------------------------
// JSON API proxies
// ---------------------------------------------------------------------------

fn backend_json_response(response: &api::BackendResponse, extra_no_store: bool) -> Response {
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

async fn api_game_servers(State(state): State<AppState>) -> Response {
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

async fn api_news(State(state): State<AppState>, uri: Uri) -> Response {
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

async fn api_release_latest(State(state): State<AppState>) -> Response {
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

async fn api_account(State(state): State<AppState>, headers: HeaderMap) -> Response {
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

async fn api_game_tickets(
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

// ---------------------------------------------------------------------------
// Page routing
// ---------------------------------------------------------------------------

async fn page_at_root(
    State(state): State<AppState>,
    Path(locale): Path<String>,
    headers: HeaderMap,
    uri: Uri,
) -> Response {
    handle_page(state, locale, String::new(), headers, uri).await
}

async fn page_dispatch(
    State(state): State<AppState>,
    Path((locale, rest)): Path<(String, String)>,
    headers: HeaderMap,
    uri: Uri,
) -> Response {
    handle_page(state, locale, rest, headers, uri).await
}

fn not_found_with_session(state: &AppState, locale: Locale) -> Response {
    let ctx = ViewCtx {
        locale,
        page: Page::Home,
        account: None,
        path: localized_path(locale, &Page::Home),
    };
    let _ = state;
    not_found_page(Some(&ctx))
}

async fn handle_page(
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

fn login_redirect_locale(
    state: &AppState,
    locale: Locale,
    session: &SessionCtx,
    retorno: &str,
) -> Response {
    let location = format!(
        "{}?retorno={}",
        localized_path(locale, &Page::Login),
        urlencoding::encode(retorno)
    );
    redirect(&location, session, state, Some(locale.code()))
}

fn login_redirect(
    state: &AppState,
    headers: &HeaderMap,
    session: &SessionCtx,
    retorno: &str,
) -> Response {
    login_redirect_locale(state, request_locale(headers), session, retorno)
}

async fn handle_account_page(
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

fn message_page(
    ctx: &ViewCtx,
    state: &AppState,
    title_key: &str,
    message_key: &str,
    retry_href: &str,
) -> Response {
    let seo = public_seo(
        state,
        ctx,
        &MESSAGES.t(ctx.locale, title_key),
        &MESSAGES.t(ctx.locale, message_key),
        false,
    );
    let href = retry_href.to_string();
    let retry_label = MESSAGES.t(ctx.locale, "Play.retry");
    let body = portal_page(
        ctx,
        "solmar",
        view! {
            {portal_intro(
                ctx,
                String::new(),
                MESSAGES.t(ctx.locale, title_key),
                MESSAGES.t(ctx.locale, message_key),
                view! {
                    <div class="portal-actions">
                        <a class=view::button_class("primary", true) href=href>{retry_label}</a>
                    </div>
                }.into_any(),
            )}
        }
        .into_any(),
    );
    let mut response = render_document(state, ctx, seo, body);
    let _ = &mut response;
    response
}

async fn handle_play_page(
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

async fn handle_admin_page(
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

fn admin_message(locale: Locale, code: &str, error: bool) -> String {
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

// ---------------------------------------------------------------------------
// Form actions
// ---------------------------------------------------------------------------

async fn action_login(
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

async fn action_register(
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

async fn action_logout(State(state): State<AppState>, headers: HeaderMap) -> Response {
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

async fn action_create_character(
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

async fn action_delete_character(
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

async fn action_restore_character(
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

async fn require_admin(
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

fn admin_redirect(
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

async fn action_admin_news_create(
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

async fn action_admin_news_update(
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

async fn action_admin_news_delete(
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

async fn action_admin_realm_create(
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

async fn action_admin_realm_maintenance(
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

async fn action_admin_account_suspend(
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

async fn action_admin_account_restore(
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

async fn action_admin_character_delete(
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

async fn action_admin_character_restore(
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

async fn action_admin_balance(
    State(state): State<AppState>,
    Path(class): Path<String>,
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
    let class_id = class_id_for_any_slug(&class)
        .unwrap_or("warrior")
        .to_string();
    let Ok(revision) = form
        .get("revision")
        .and_then(|value| value.parse::<i64>().ok())
        .ok_or(())
    else {
        return admin_redirect(
            &state,
            &session,
            locale,
            &[
                ("balanceClass", class_id),
                ("erro", "invalid_request".into()),
            ],
            "#balance-editor",
        );
    };
    let reason = form
        .get("reason")
        .map(|value| value.trim().to_string())
        .unwrap_or_default();
    let mut stats = StatsMap::new();
    for key in BALANCE_STAT_KEYS {
        let form_key = format!("stat_{key}");
        let Some(value) = form
            .get(&form_key)
            .and_then(|value| value.parse::<i64>().ok())
        else {
            return admin_redirect(
                &state,
                &session,
                locale,
                &[
                    ("balanceClass", class_id),
                    ("erro", "invalid_request".into()),
                ],
                "#balance-editor",
            );
        };
        stats.insert(key.to_string(), value);
    }
    match state
        .backend
        .admin_update_balance(&access, &class_id, revision, &stats, &reason)
        .await
    {
        Ok(()) => admin_redirect(
            &state,
            &session,
            locale,
            &[("balanceClass", class_id), ("ok", "balanceSaved".into())],
            "#balance-editor",
        ),
        Err(error) => admin_redirect(
            &state,
            &session,
            locale,
            &[("balanceClass", class_id), ("erro", error.code)],
            "#balance-editor",
        ),
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_retorno_blocks_external_and_scheme_relative_urls() {
        assert_eq!(
            safe_retorno(Some(&"/pt/conta".to_string())),
            Some("/pt/conta".to_string())
        );
        assert_eq!(safe_retorno(Some(&"//evil.example".to_string())), None);
        assert_eq!(
            safe_retorno(Some(&"https://evil.example".to_string())),
            None
        );
        assert_eq!(safe_retorno(Some(&"/pt/conta\r\nX: y".to_string())), None);
    }

    #[test]
    fn admin_messages_translate() {
        let locale = Locale::Pt;
        assert_eq!(
            admin_message(locale, "newsSaved", false),
            MESSAGES.t(locale, "News.saved")
        );
        assert_eq!(
            admin_message(locale, "conflict", true),
            MESSAGES.t(locale, "Balance.conflict")
        );
    }
}

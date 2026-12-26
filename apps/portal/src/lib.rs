#![recursion_limit = "1024"]
mod metadata;
use metadata::*;
mod proxies;
use proxies::*;
mod pages;
use pages::*;
mod account;
use account::*;
mod play;
use play::*;
mod admin;
use admin::*;
mod auth;
use auth::*;
mod admin_news;
use admin_news::*;
mod admin_realms;
use admin_realms::*;
mod moderation;
use moderation::*;
mod balance;
use balance::*;

pub mod api;
pub mod i18n;
pub mod session;
pub mod state;
pub mod view;

use crate::api::AccountPermissions;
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

use crate::api::StatsMap;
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

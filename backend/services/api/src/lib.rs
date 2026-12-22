pub mod auth;
mod balance;
pub mod config;
pub mod error;
pub mod mapping;
mod news;
pub mod routes;
pub mod state;

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::middleware;
use axum::routing::{delete, get, post, put};

use crate::state::AppState;

pub fn build_app(state: AppState) -> Router {
    let guard_state = state.clone();
    Router::new()
        .route("/health/live", get(routes::health_live))
        .route("/health/ready", get(routes::health_ready))
        .route("/v1/accounts", post(routes::register))
        .route("/v1/auth/login", post(routes::login))
        .route("/v1/auth/me", get(routes::me))
        .route("/v1/auth/refresh", post(routes::refresh))
        .route("/v1/auth/logout", post(routes::logout))
        .route(
            "/v1/account/characters",
            get(routes::list_characters).post(routes::create_character),
        )
        .route(
            "/v1/account/characters/{id}",
            delete(routes::delete_character),
        )
        .route(
            "/v1/account/characters/{id}/restore",
            post(routes::restore_character),
        )
        .route("/v1/game-servers", get(routes::list_game_servers))
        .route("/v1/admin/game-servers", post(routes::create_realm))
        .route("/v1/admin/balance", get(balance::list))
        .route("/v1/admin/balance/{class}", put(balance::update))
        .route("/v1/news", get(news::list))
        .route("/v1/admin/news", post(news::publish))
        .route("/v1/admin/news/{id}", put(news::edit).delete(news::remove))
        .route("/v1/game-tickets", post(routes::create_game_ticket))
        .route(
            "/v1/client-releases/windows/latest",
            get(routes::latest_release),
        )
        .route(
            "/v1/client-releases/windows/download-session",
            post(routes::create_download_session),
        )
        .route("/v1/admin/overview", get(routes::admin_overview))
        .route("/v1/admin/accounts", get(routes::admin_accounts))
        .route(
            "/v1/admin/accounts/{account_id}/characters",
            get(routes::admin_characters),
        )
        .route(
            "/v1/admin/accounts/{account_id}/suspend",
            post(routes::admin_suspend),
        )
        .route(
            "/v1/admin/accounts/{account_id}/restore",
            post(routes::admin_restore),
        )
        .route(
            "/v1/admin/accounts/{account_id}/characters/{character_id}",
            delete(routes::admin_delete_character),
        )
        .route(
            "/v1/admin/accounts/{account_id}/characters/{character_id}/restore",
            post(routes::admin_restore_character),
        )
        .route(
            "/v1/admin/game-servers/{server_id}/maintenance",
            put(routes::admin_maintenance),
        )
        .route("/v1/admin/audit", get(routes::admin_audit))
        .route(
            "/v1/admin/ai-memories",
            get(routes::admin_list_memories).post(routes::admin_create_memory),
        )
        .with_state(state)
        .layer(DefaultBodyLimit::max(32 * 1024))
        .layer(middleware::from_fn_with_state(
            guard_state,
            routes::request_guard,
        ))
}

pub fn now_rfc3339() -> String {
    auth::now_rfc3339()
}

use axum::{Router, extract::State, http::StatusCode, routing::get};
use serde_json::{Value, json};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use toph_persistence::Store;

#[derive(Clone)]
struct HttpState {
    store: Store,
    ready: Arc<AtomicBool>,
}

pub fn router(store: Store, ready: Arc<AtomicBool>) -> Router {
    Router::new()
        .route("/health/live", get(health_live))
        .route("/health/ready", get(health_ready))
        .with_state(HttpState { store, ready })
}

async fn health_live() -> axum::Json<Value> {
    axum::Json(json!({"status": "ok", "service": "toph-game"}))
}

async fn health_ready(
    State(state): State<HttpState>,
) -> Result<axum::Json<Value>, (StatusCode, axum::Json<Value>)> {
    if !state.ready.load(Ordering::Acquire) {
        return Err((
            StatusCode::SERVICE_UNAVAILABLE,
            axum::Json(json!({"status":"transport_unavailable"})),
        ));
    }
    state.store.health().await.map_err(|_| {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            axum::Json(json!({"status": "database_unavailable"})),
        )
    })?;
    Ok(axum::Json(json!({"status": "ready"})))
}

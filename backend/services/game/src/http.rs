use std::net::SocketAddr;

use axum::Router;
use axum::extract::State;
use axum::extract::ws::{Message as ClientMessage, WebSocket, WebSocketUpgrade};
use axum::http::{StatusCode, Uri};
use axum::response::Response;
use axum::routing::get;
use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use tokio_tungstenite::tungstenite::Message as UpstreamMessage;
use toph_persistence::Store;

#[derive(Clone)]
pub struct HttpState {
    pub store: Store,
    /// Base URL of the internal Lightyear WebSocket server, e.g. `ws://127.0.0.1:8085`.
    pub ws_internal_base: String,
}

pub fn ws_internal_base(ws_bind_addr: &str) -> String {
    match ws_bind_addr.parse::<SocketAddr>() {
        Ok(addr) if addr.ip().is_unspecified() => format!("ws://127.0.0.1:{}", addr.port()),
        _ => format!("ws://{ws_bind_addr}"),
    }
}

pub fn router(store: Store, ws_bind_addr: &str) -> Router {
    let state = HttpState {
        store,
        ws_internal_base: ws_internal_base(ws_bind_addr),
    };
    Router::new()
        .route("/health/live", get(health_live))
        .route("/health/ready", get(health_ready))
        .route("/ws", get(ws_proxy))
        .with_state(state)
}

async fn health_live() -> axum::Json<Value> {
    axum::Json(json!({"status": "ok", "service": "toph-game"}))
}

async fn health_ready(
    State(state): State<HttpState>,
) -> Result<axum::Json<Value>, (StatusCode, axum::Json<Value>)> {
    state.store.health().await.map_err(|_| {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            axum::Json(json!({"status": "database_unavailable"})),
        )
    })?;
    Ok(axum::Json(json!({"status": "ready"})))
}

async fn ws_proxy(ws: WebSocketUpgrade, State(state): State<HttpState>, uri: Uri) -> Response {
    let path = uri
        .path_and_query()
        .map(|value| value.as_str())
        .unwrap_or("/ws");
    let target = format!("{}{}", state.ws_internal_base, path);
    ws.on_upgrade(move |socket| proxy_socket(socket, target))
}

async fn proxy_socket(client: WebSocket, target: String) {
    let Ok((upstream, _)) = tokio_tungstenite::connect_async(&target).await else {
        return;
    };
    let (mut upstream_tx, mut upstream_rx) = upstream.split();
    let (mut client_tx, mut client_rx) = client.split();

    let client_to_upstream = async {
        while let Some(Ok(message)) = client_rx.next().await {
            let forwarded = match message {
                ClientMessage::Binary(data) => UpstreamMessage::Binary(data.to_vec().into()),
                ClientMessage::Text(text) => UpstreamMessage::Text(text.to_string().into()),
                ClientMessage::Ping(data) => UpstreamMessage::Ping(data.to_vec().into()),
                ClientMessage::Pong(data) => UpstreamMessage::Pong(data.to_vec().into()),
                ClientMessage::Close(_) => {
                    let _ = upstream_tx.send(UpstreamMessage::Close(None)).await;
                    break;
                }
            };
            if upstream_tx.send(forwarded).await.is_err() {
                break;
            }
        }
    };

    let upstream_to_client = async {
        while let Some(Ok(message)) = upstream_rx.next().await {
            let forwarded = match message {
                UpstreamMessage::Binary(data) => ClientMessage::Binary(data.to_vec().into()),
                UpstreamMessage::Text(text) => ClientMessage::Text(text.to_string().into()),
                UpstreamMessage::Ping(data) => ClientMessage::Ping(data.to_vec().into()),
                UpstreamMessage::Pong(data) => ClientMessage::Pong(data.to_vec().into()),
                UpstreamMessage::Close(_) => {
                    let _ = client_tx.send(ClientMessage::Close(None)).await;
                    break;
                }
                UpstreamMessage::Frame(_) => continue,
            };
            if client_tx.send(forwarded).await.is_err() {
                break;
            }
        }
    };

    tokio::select! {
        _ = client_to_upstream => {}
        _ = upstream_to_client => {}
    }
}

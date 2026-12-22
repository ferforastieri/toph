mod combat;
pub mod config;
pub mod runner;
pub mod state;

use axum::Router;
use axum::extract::ws::{Message, WebSocket};
use axum::extract::{State, WebSocketUpgrade};
use axum::http::StatusCode;
use axum::routing::get;
use chrono::{DateTime, SecondsFormat};
use serde_json::{Value, json};
use tokio::sync::broadcast;
use toph_persistence::Store;
use toph_protocol::{CharacterResponse, ClientMessage, ErrorResponse, PositionDto, ServerMessage};
use toph_security::verify_game_ticket;
use uuid::Uuid;

use crate::runner::{PersistSnapshot, SpawnPlayerRequest};
use crate::state::{GameState, authenticate_account, now_rfc3339};

pub fn build_app(state: GameState) -> Router {
    Router::new()
        .route("/health/live", get(health_live))
        .route("/health/ready", get(health_ready))
        .route("/ws", get(ws_handler))
        .with_state(state)
}

pub fn spawn_persistence_worker(
    store: Store,
    rx: tokio::sync::mpsc::UnboundedReceiver<PersistSnapshot>,
) {
    tokio::spawn(async move {
        let mut rx = rx;
        while let Some(snapshot) = rx.recv().await {
            persist_snapshot(&store, snapshot).await;
        }
    });
}

// The primary realm keeps the pre-existing position and snapshot keys.
fn scoped(realm: &str, key: &str) -> String {
    if realm.is_empty() {
        key.to_owned()
    } else {
        format!("{realm}:{key}")
    }
}

async fn persist_snapshot(store: &Store, snapshot: PersistSnapshot) {
    let mut failed = Vec::new();
    for (id, progress) in snapshot.changes {
        if let Err(error) = store.save_progress(&id, progress).await {
            tracing::warn!(%error,"failed to save player progress");
            failed.push(id);
        }
    }
    if let Some(confirmed) = snapshot.confirmed {
        let _ = confirmed.send(failed);
    }
    if snapshot.players.is_empty() {
        return;
    }
    let updated_at = now_rfc3339();
    let mut positions = Vec::with_capacity(snapshot.players.len());
    for player in &snapshot.players {
        positions.push(json!({
            "characterId": player.character_id,
            "x": player.x,
            "y": player.y,
        }));
        if let Err(error) = store
            .save_character_position(
                &scoped(&snapshot.realm, &player.character_id),
                &snapshot.world_id,
                f64::from(player.x),
                f64::from(player.y),
                &updated_at,
            )
            .await
        {
            tracing::warn!(%error, "failed to persist character position");
        }
    }
    let positions_json = serde_json::to_string(&positions).unwrap_or_else(|_| "[]".into());
    if let Err(error) = store
        .save_world_snapshot(
            &scoped(&snapshot.realm, &snapshot.world_id),
            snapshot.tick as i64,
            &positions_json,
            &updated_at,
        )
        .await
    {
        tracing::warn!(%error, "failed to persist world snapshot");
    }
}

async fn health_live() -> axum::Json<Value> {
    axum::Json(json!({"status": "ok"}))
}

async fn health_ready(
    State(state): State<GameState>,
) -> Result<axum::Json<Value>, (StatusCode, axum::Json<ErrorResponse>)> {
    state.store.health().await.map_err(|_| {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            axum::Json(ErrorResponse {
                error: "database_unavailable".into(),
            }),
        )
    })?;
    Ok(axum::Json(json!({"status": "ready"})))
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<GameState>,
) -> axum::response::Response {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

struct EnteredContext {
    session_id: String,
}

async fn send_message(socket: &mut WebSocket, message: &ServerMessage) -> bool {
    let Ok(text) = serde_json::to_string(message) else {
        return false;
    };
    socket.send(Message::Text(text.into())).await.is_ok()
}

async fn send_error(socket: &mut WebSocket, code: &str) -> bool {
    send_message(
        socket,
        &ServerMessage::Error {
            code: code.to_string(),
        },
    )
    .await
}

async fn handle_socket(mut socket: WebSocket, state: GameState) {
    let mut events = state.simulation.subscribe();
    let mut authenticated: Option<(i64, String)> = None;
    let mut entered: Option<EnteredContext> = None;

    loop {
        tokio::select! {
            incoming = socket.recv() => {
                let Some(incoming) = incoming else { break; };
                let text = match incoming {
                    Ok(Message::Text(text)) => text,
                    Ok(Message::Close(_)) => break,
                    Ok(_) => continue,
                    Err(_) => break,
                };
                let message: ClientMessage = match serde_json::from_str(text.as_str()) {
                    Ok(message) => message,
                    Err(_) => {
                        if !send_error(&mut socket, "invalid_message").await { break; }
                        continue;
                    }
                };
                match message {
                    ClientMessage::Authenticate { ticket } => {
                        if authenticated.is_some() {
                            if !send_error(&mut socket, "already_authenticated").await { break; }
                            continue;
                        }
                        let claims = match verify_game_ticket(&state.config.game_ticket_signing_key, &ticket) {
                            Ok(claims) => claims,
                            Err(_) => {
                                send_error(&mut socket, "invalid_game_ticket").await;
                                break;
                            }
                        };
                        if claims.server_id != state.config.server_id && !state.store.realms().await.is_ok_and(|realms| realms.iter().any(|r|r.server_id == claims.server_id)) {
                            send_error(&mut socket, "invalid_game_ticket").await;
                            break;
                        }
                        let Ok(account_id) = claims.sub.parse::<i64>() else {
                            send_error(&mut socket, "invalid_game_ticket").await;
                            break;
                        };
                        let Ok(Some((account, characters))) = authenticate_account(&state, account_id).await else {
                            send_error(&mut socket, "account_unavailable").await;
                            break;
                        };
                        let expires_at = DateTime::from_timestamp(claims.exp, 0)
                            .map(|dt| dt.to_rfc3339_opts(SecondsFormat::Secs, true))
                            .unwrap_or_else(|| "1970-01-01T00:00:00Z".into());
                        match state.store.consume_ticket(&claims.jti, &expires_at, &now_rfc3339()).await {
                            Ok(true) => {}
                            Ok(false) => {
                                send_error(&mut socket, "ticket_already_used").await;
                                break;
                            }
                            Err(_) => {
                                send_error(&mut socket, "internal_error").await;
                                break;
                            }
                        }
                        let characters_payload: Vec<CharacterResponse> = characters
                            .iter()
                            .map(|character| CharacterResponse {
                                id: character.character_id.clone(),
                                name: character.name.clone(),
                                archetype: character.archetype.clone(),
                                gender: character.gender.clone(),
                                level: character.level,
                                hp_percent: character.hp_percent,
                                mana_percent: character.mana_percent,
                                created_at: character.created_at.clone(),
                                deletion_scheduled_at: character.deletion_scheduled_at.clone(),
                            })
                            .collect();
                        let account_id = account.account_id;
                        let user_name = account.user_name.clone();
                        authenticated = Some((account_id, claims.server_id));
                        if !send_message(&mut socket, &ServerMessage::Authenticated {
                            account_id,
                            user_name,
                            characters: characters_payload,
                        }).await { break; }
                    }
                    ClientMessage::EnterWorld { character_id } => {
                        let Some((account_id, server_id)) = authenticated.as_ref() else {
                            if !send_error(&mut socket, "not_authenticated").await { break; }
                            continue;
                        };
                        if entered.is_some() {
                            if !send_error(&mut socket, "already_in_world").await { break; }
                            continue;
                        }
                        let load_started = std::time::Instant::now();
                        let character = match state.store.find_character_for_account(*account_id, &character_id).await {
                            Ok(Some(character)) => character,
                            Ok(None) => {
                                if !send_error(&mut socket, "character_not_found").await { break; }
                                continue;
                            }
                            Err(_) => {
                                if !send_error(&mut socket, "internal_error").await { break; }
                                continue;
                            }
                        };
                        if character.deletion_scheduled_at.is_some() {
                            if !send_error(&mut socket, "character_pending_deletion").await { break; }
                            continue;
                        }
                        if !matches!(state.store.get_maintenance(server_id).await, Ok(None) | Ok(Some(toph_persistence::MaintenanceRecord{enabled:false,..}))) {
                            send_error(&mut socket, "server_unavailable").await;
                            break;
                        }
                        let realm = if server_id == &state.config.server_id { String::new() } else { server_id.clone() };
                        let position = match state.store.load_character_position(&scoped(&realm, &character_id)).await {
                            Ok(Some(saved)) if saved.world_id == state.config.world_id => (saved.x as f32, saved.y as f32),
                            _ => (0.0, 0.0),
                        };
                        let session_id = Uuid::new_v4().to_string();
                        let initial_players = match state.simulation.spawn_player(SpawnPlayerRequest {
                            load_started,
                            progress:toph_persistence::models::Progress{
                                hp_percent:character.hp_percent,mana_percent:character.mana_percent,level:character.level,
                                xp:character.xp,crystals:character.crystals,potions:character.potions
                            },
                            realm,
                            session_id: session_id.clone(),
                            account_id: *account_id,
                            character_id: character_id.clone(),
                            name: character.name.clone(),
                            archetype: character.archetype.clone(),
                            position,
                        }).await {
                            Ok(players) => players,
                            Err(code) => {
                                if !send_error(&mut socket, &code).await { break; }
                                continue;
                            }
                        };
                        entered = Some(EnteredContext { session_id });
                        let position = initial_players.iter()
                            .find(|player| player.character_id == character_id)
                            .map_or(position, |player| (player.x, player.y));
                        if !send_message(&mut socket, &ServerMessage::EnteredWorld {
                            server_id: server_id.clone(),
                            world_id: state.config.world_id.clone(),
                            character_id,
                            tick_rate_hz: state.config.tick_rate_hz,
                            position: PositionDto { x: position.0, y: position.1 },
                            players: initial_players,
                        }).await { break; }
                    }
                    ClientMessage::Attack{..}|ClientMessage::Collect{..}|ClientMessage::Drink=>{
                        let Some(context)=entered.as_ref() else {
                            if !send_error(&mut socket,"not_in_world").await {break;}
                            continue;
                        };
                        let action=match message {
                            ClientMessage::Attack{target,skill}=>combat::Action::Attack(target,skill),
                            ClientMessage::Collect{drop_id} if drop_id.len()==36=>combat::Action::Collect(drop_id),
                            ClientMessage::Drink=>combat::Action::Drink,
                            _=>continue,
                        };
                        state.simulation.act(context.session_id.clone(),action);
                    }
                    ClientMessage::Move { dx, dy } => {
                        let Some(context) = entered.as_ref() else {
                            if !send_error(&mut socket, "not_in_world").await { break; }
                            continue;
                        };
                        state.simulation.queue_move(context.session_id.clone(), dx, dy);
                    }
                    ClientMessage::LeaveWorld => {
                        if let Some(context) = entered.take() {
                            state.simulation.remove_player(context.session_id);
                        }
                    }
                    ClientMessage::Ping => {
                        if !send_message(&mut socket, &ServerMessage::Pong {
                            server_time: now_rfc3339(),
                        }).await { break; }
                    }
                }
            }
            event = events.recv() => {
                match event {
                    Ok(event) => {
                        let Some(context) = entered.as_ref() else { continue; };
                        if event.session_id != context.session_id {
                            continue;
                        }
                        if !send_message(&mut socket, &ServerMessage::Snapshot {
                            combat:event.combat,
                            tick: event.tick,
                            players: event.players,
                        }).await {
                            break;
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
        }
    }

    if let Some(context) = entered {
        state.simulation.remove_player(context.session_id);
    }
}

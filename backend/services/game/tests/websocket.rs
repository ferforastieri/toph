use std::sync::Arc;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use tokio::net::TcpListener;
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::Message as WsMessage;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async};
use toph_domain::{Account, Character};
use toph_game::config::{DEV_GAME_TICKET_KEY, GameConfig};
use toph_game::runner::SimulationHandle;
use toph_game::state::{GameState, now_rfc3339};
use toph_game::{build_app, spawn_persistence_worker};
use toph_persistence::{Store, SurrealConfig};
use toph_protocol::{ClientMessage, ServerMessage};
use toph_security::{hash_password, issue_game_ticket};

type ClientWs = WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>;

async fn send(ws: &mut ClientWs, message: &ClientMessage) {
    let text = serde_json::to_string(message).unwrap();
    ws.send(WsMessage::Text(text.into())).await.unwrap();
}

async fn recv(ws: &mut ClientWs) -> ServerMessage {
    loop {
        let frame = timeout(Duration::from_secs(3), ws.next())
            .await
            .expect("websocket timeout")
            .expect("websocket closed")
            .expect("websocket error");
        if let WsMessage::Text(text) = frame {
            let text: &str = text.as_ref();
            return serde_json::from_str(text).unwrap();
        }
    }
}

async fn setup() -> (GameConfig, Store, u16, String, String) {
    let surreal = SurrealConfig::memory();
    let store = Store::connect(&surreal).await.unwrap();
    store.apply_schema().await.unwrap();
    let created_at = now_rfc3339();
    let account = Account::new(
        777,
        "Toph",
        hash_password("senha-forte-123").unwrap(),
        created_at.clone(),
    );
    assert!(store.create_account(&account).await.unwrap());
    let mut character = Character::new(
        "char-1".into(),
        777,
        "Asta",
        "warrior",
        "female",
        created_at,
    );
    character.hp_percent = 63;
    character.mana_percent = 0;
    store.create_character(&character).await.unwrap();
    let config = GameConfig::test(surreal);
    let (persistence_tx, persistence_rx) = tokio::sync::mpsc::unbounded_channel();
    spawn_persistence_worker(store.clone(), persistence_rx);
    let simulation = SimulationHandle::spawn(&config, persistence_tx);
    let state = GameState::new(Arc::new(config.clone()), store.clone(), simulation)
        .await
        .unwrap();
    let app = build_app(state);
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    let (ticket, _) = issue_game_ticket(DEV_GAME_TICKET_KEY, 777, &config.server_id, 120).unwrap();
    (config, store, port, ticket, "char-1".into())
}

#[tokio::test]
async fn websocket_authenticates_enters_move_and_persists() {
    let (config, store, port, ticket, character_id) = setup().await;
    let (mut ws, _) = connect_async(format!("ws://127.0.0.1:{port}/ws"))
        .await
        .unwrap();

    send(
        &mut ws,
        &ClientMessage::Authenticate {
            ticket: ticket.clone(),
        },
    )
    .await;
    match recv(&mut ws).await {
        ServerMessage::Authenticated {
            account_id,
            user_name,
            characters,
        } => {
            assert_eq!(account_id, 777);
            assert_eq!(user_name, "Toph");
            assert_eq!(characters.len(), 1);
            assert_eq!(characters[0].hp_percent, 63);
            assert_eq!(characters[0].mana_percent, 0);
        }
        other => panic!("expected Authenticated, got {other:?}"),
    }

    send(
        &mut ws,
        &ClientMessage::EnterWorld {
            character_id: character_id.clone(),
        },
    )
    .await;
    match recv(&mut ws).await {
        ServerMessage::EnteredWorld {
            server_id,
            world_id,
            character_id: entered_id,
            tick_rate_hz,
            position,
            players,
        } => {
            assert_eq!(server_id, config.server_id);
            assert_eq!(world_id, config.world_id);
            assert_eq!(entered_id, character_id);
            assert_eq!(tick_rate_hz, 20);
            assert_eq!((position.x, position.y), (0.0, 0.0));
            assert_eq!(players.len(), 1);
        }
        other => panic!("expected EnteredWorld, got {other:?}"),
    }

    send(&mut ws, &ClientMessage::Move { dx: 1.0, dy: 0.0 }).await;
    let moved = timeout(Duration::from_secs(3), async {
        loop {
            if let ServerMessage::Snapshot { players, .. } = recv(&mut ws).await
                && let Some(player) = players
                    .iter()
                    .find(|player| player.character_id == "char-1")
                && player.x > 0.3
            {
                return true;
            }
        }
    })
    .await
    .expect("player did not move");
    assert!(moved);

    send(&mut ws, &ClientMessage::Ping).await;
    let pong = timeout(Duration::from_secs(3), async {
        loop {
            if let ServerMessage::Pong { .. } = recv(&mut ws).await {
                return true;
            }
        }
    })
    .await
    .expect("pong timeout");
    assert!(pong);

    let mut persisted = false;
    for _ in 0..30 {
        if let Some(saved) = store.load_character_position("char-1").await.unwrap()
            && saved.x > 0.1
        {
            persisted = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert!(persisted, "character position was not persisted");
    ws.close(None).await.unwrap();

    let (mut reused, _) = connect_async(format!("ws://127.0.0.1:{port}/ws"))
        .await
        .unwrap();
    send(&mut reused, &ClientMessage::Authenticate { ticket }).await;
    match recv(&mut reused).await {
        ServerMessage::Error { code } => assert_eq!(code, "ticket_already_used"),
        other => panic!("expected ticket_already_used, got {other:?}"),
    }
}

#[tokio::test]
async fn invalid_ticket_is_rejected_before_world_entry() {
    let (_config, _store, port, _ticket, _) = setup().await;
    let (mut ws, _) = connect_async(format!("ws://127.0.0.1:{port}/ws"))
        .await
        .unwrap();
    send(
        &mut ws,
        &ClientMessage::Authenticate {
            ticket: "not-a-ticket".into(),
        },
    )
    .await;
    match recv(&mut ws).await {
        ServerMessage::Error { code } => assert_eq!(code, "invalid_game_ticket"),
        other => panic!("expected invalid_game_ticket, got {other:?}"),
    }
}

async fn snapshot(
    ws: &mut ClientWs,
    ready: impl Fn(&toph_protocol::CombatView) -> bool,
) -> Box<toph_protocol::CombatView> {
    timeout(Duration::from_secs(9), async {
        loop {
            match recv(ws).await {
                ServerMessage::Snapshot { combat, .. } if ready(&combat) => return combat,
                ServerMessage::Error { code } => panic!("unexpected error: {code}"),
                _ => {}
            }
        }
    })
    .await
    .expect("missing combat update")
}

#[tokio::test]
async fn live_profile_changes_and_collected_progress_survive_reentry() {
    use toph_persistence::{AuditRecord, models::BalanceRecord};
    use toph_protocol::balance::Stats;
    let (_, store, port, ticket, _) = setup().await;
    let hero = Character::new(
        "rifle".into(),
        777,
        "Hunter",
        "soldier",
        "male",
        now_rfc3339(),
    );
    store.create_character(&hero).await.unwrap();
    store
        .save_character_position("rifle", "solmar", 0., -5., &now_rfc3339())
        .await
        .unwrap();
    let (mut ws, _) = connect_async(format!("ws://127.0.0.1:{port}/ws"))
        .await
        .unwrap();
    send(&mut ws, &ClientMessage::Authenticate { ticket }).await;
    assert!(matches!(
        recv(&mut ws).await,
        ServerMessage::Authenticated { .. }
    ));
    let enter = ClientMessage::EnterWorld {
        character_id: "rifle".into(),
    };
    send(&mut ws, &enter).await;
    let initial = snapshot(&mut ws, |_| true).await;
    assert_eq!(initial.stats, Stats::initial("soldier"));
    let stats = Stats {
        magic_attack: 120,
        mana_regen: 0,
        xp_boost: 400,
        extra_drop: 0,
        ..initial.stats
    };
    assert!(
        store
            .save_balance(
                BalanceRecord {
                    archetype: "soldier".into(),
                    revision: 1,
                    payload: serde_json::to_string(&stats).unwrap(),
                },
                AuditRecord {
                    audit_id: 1,
                    administrator_account_id: 777,
                    action: "balance.update".into(),
                    target: "soldier".into(),
                    details: "test".into(),
                    created_at: now_rfc3339(),
                }
            )
            .await
            .unwrap()
    );
    snapshot(&mut ws, |c| c.stats == stats).await;
    send(
        &mut ws,
        &ClientMessage::Attack {
            target: 1,
            skill: true,
        },
    )
    .await;
    let kill = snapshot(&mut ws, |c| !c.drops.is_empty()).await;
    assert_eq!((kill.mana, kill.xp, kill.crystals), (86, 0, 0));
    let collect = ClientMessage::Collect {
        drop_id: kill.drops[0].id.clone(),
    };
    send(&mut ws, &collect).await;
    snapshot(&mut ws, |c| c.drops.is_empty() && c.level == 2).await;
    send(&mut ws, &collect).await;
    send(&mut ws, &ClientMessage::LeaveWorld).await;
    send(&mut ws, &enter).await;
    timeout(Duration::from_secs(3), async {
        while !matches!(recv(&mut ws).await, ServerMessage::EnteredWorld { .. }) {}
    })
    .await
    .unwrap();
    let again = snapshot(&mut ws, |_| true).await;
    assert_eq!((again.level, again.xp, again.crystals), (2, 25, 1));
    timeout(Duration::from_secs(3), async {
        loop {
            let saved = store
                .find_character_for_account(777, "rifle")
                .await
                .unwrap()
                .unwrap();
            if saved.level == 2 {
                assert_eq!((saved.xp, saved.crystals), (25, 1));
                break;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    })
    .await
    .unwrap();
}

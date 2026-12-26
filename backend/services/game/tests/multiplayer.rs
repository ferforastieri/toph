use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener as StdTcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use bevy::prelude::*;
use lightyear::prelude::client::input::InputSystems;
use lightyear::prelude::client::*;
use lightyear::prelude::input::native::{ActionState, InputMarker};
use lightyear::prelude::*;
use lightyear::websocket::client::WebSocketClientIo;
use lightyear::websocket::prelude::client::ClientConfig;
use tokio::net::TcpListener;
use toph_domain::{Account, Character};
use toph_game::config::{DEV_GAME_TICKET_KEY, GameConfig};
use toph_game::game::build_app;
use toph_game::http;
use toph_game::persist::spawn_persistence_worker;
use toph_game_protocol::{AuthRequest, AuthResult, GameChannel, GameEvent};
use toph_persistence::{Store, SurrealConfig};
use toph_security::{hash_password, issue_game_ticket};
use toph_simulation::{
    MobHealth, NodeReady, PlayerIdentity, PlayerInput, PlayerProgress, PlayerVitals, Position,
    WorldMap, apply_player_input,
};

fn free_port() -> u16 {
    let listener = StdTcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    listener.local_addr().unwrap().port()
}

async fn seed_account(
    store: &Store,
    account_id: i64,
    user_name: &str,
    characters: &[(&str, &str, &str)],
) {
    let created_at = toph_game::persist::now_rfc3339();
    let account = Account::new(
        account_id,
        user_name,
        hash_password("senha-forte-123").unwrap(),
        created_at.clone(),
    );
    assert!(store.create_account(&account).await.unwrap());
    for (character_id, name, archetype) in characters {
        let character = Character::new(
            (*character_id).into(),
            account_id,
            name,
            archetype,
            "female",
            created_at.clone(),
        );
        store.create_character(&character).await.unwrap();
    }
}

struct ServerHarness {
    _store: Store,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
    http_task: tokio::task::JoinHandle<()>,
}

impl Drop for ServerHarness {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
        self.http_task.abort();
    }
}

async fn start_server(store: Store, config: Arc<GameConfig>) -> ServerHarness {
    let ws_bind_addr = config.ws_bind_addr.clone();
    let (persistence_tx, persistence_rx) = tokio::sync::mpsc::unbounded_channel();
    spawn_persistence_worker(store.clone(), persistence_rx);
    let listener = TcpListener::bind(&config.bind_addr).await.unwrap();
    let router = http::router(store.clone(), &config.ws_bind_addr);
    let http_task = tokio::spawn(async move {
        let _ = axum::serve(listener, router).await;
    });
    let stop = Arc::new(AtomicBool::new(false));
    let thread_stop = stop.clone();
    let runtime = tokio::runtime::Handle::current();
    let thread_store = store.clone();
    let thread = std::thread::spawn(move || {
        let mut app = build_app(config, thread_store, persistence_tx, runtime).unwrap();
        app.finish();
        app.cleanup();
        while !thread_stop.load(Ordering::Relaxed) {
            app.update();
            std::thread::sleep(Duration::from_millis(4));
        }
    });
    // Wait until the internal Lightyear WebSocket is accepting connections so
    // the HTTP proxy never races the server startup on slow CI runners.
    let ws_addr: SocketAddr = ws_bind_addr.parse().unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    while TcpStream::connect(ws_addr).is_err() {
        assert!(
            Instant::now() < deadline,
            "game WebSocket did not start on {ws_addr}"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    ServerHarness {
        _store: store,
        stop,
        thread: Some(thread),
        http_task,
    }
}

#[derive(Clone, Debug, Default)]
struct ClientProbe {
    connected: bool,
    timeline_synced: bool,
    auth: Option<AuthResult>,
    local: Option<Position>,
    progress: Option<PlayerProgress>,
    progress_owners: std::collections::HashSet<String>,
    players: Vec<(String, f32, f32)>,
    mobs: Vec<(f32, f32, i32, bool)>,
    nodes_ready: usize,
}

#[derive(Resource, Clone)]
struct ProbeHandle(Arc<Mutex<ClientProbe>>);

#[derive(Resource, Clone)]
struct DesiredInput(Arc<Mutex<PlayerInput>>);

#[derive(Resource, Clone)]
struct ClientWorld(Arc<WorldMap>);

#[derive(Resource, Clone)]
struct ClientAuth {
    ticket: String,
    character_id: String,
    sent: bool,
}

#[derive(Resource, Clone)]
struct ClientBoot {
    ws_url: String,
    server_addr: SocketAddr,
}

struct ClientHarness {
    probe: Arc<Mutex<ClientProbe>>,
    input: Arc<Mutex<PlayerInput>>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Drop for ClientHarness {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn build_client_app(
    probe: Arc<Mutex<ClientProbe>>,
    input: Arc<Mutex<PlayerInput>>,
    ticket: String,
    character_id: String,
    ws_url: String,
) -> App {
    let server_addr: SocketAddr = ws_url
        .trim_start_matches("ws://")
        .trim_end_matches("/ws")
        .parse()
        .unwrap();
    let mut app = App::new();
    app.add_plugins(
        MinimalPlugins.set(bevy::app::ScheduleRunnerPlugin::run_loop(
            Duration::from_secs_f64(1.0 / 120.0),
        )),
    );
    app.add_plugins(bevy::input::InputPlugin);
    app.add_plugins(bevy::state::app::StatesPlugin);
    app.add_plugins(ClientPlugins {
        tick_duration: Duration::from_secs_f64(1.0 / 60.0),
    });
    app.add_plugins(toph_game_protocol::GameProtocolPlugin);
    app.insert_resource(PredictionManager::default());
    app.insert_resource(ProbeHandle(probe));
    app.insert_resource(DesiredInput(input));
    app.insert_resource(ClientWorld(Arc::new(WorldMap::solmar())));
    app.insert_resource(ClientAuth {
        ticket,
        character_id,
        sent: false,
    });
    app.insert_resource(ClientBoot {
        ws_url,
        server_addr,
    });
    app.add_systems(Startup, client_startup);
    app.add_systems(Startup, configure_input_delay);
    app.add_systems(
        FixedPreUpdate,
        buffer_input.in_set(InputSystems::WriteClientInputs),
    );
    app.add_systems(FixedUpdate, predict_movement);
    app.add_systems(
        Update,
        (
            send_auth_when_connected,
            receive_auth,
            receive_events,
            record_probe,
        )
            .chain(),
    );
    app.add_observer(handle_controlled_spawn);
    app.finish();
    app.cleanup();
    app
}

fn start_client(ws_url: String, ticket: String, character_id: String) -> ClientHarness {
    let probe = Arc::new(Mutex::new(ClientProbe::default()));
    let input = Arc::new(Mutex::new(PlayerInput::default()));
    let stop = Arc::new(AtomicBool::new(false));
    let thread_stop = stop.clone();
    let thread_probe = probe.clone();
    let thread_input = input.clone();
    let thread = std::thread::spawn(move || {
        let mut app = build_client_app(thread_probe, thread_input, ticket, character_id, ws_url);
        while !thread_stop.load(Ordering::Relaxed) {
            app.update();
            std::thread::sleep(Duration::from_millis(4));
        }
    });
    ClientHarness {
        probe,
        input,
        stop,
        thread: Some(thread),
    }
}

fn client_startup(mut commands: Commands, boot: Res<ClientBoot>) {
    let local_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0);
    let entity = commands
        .spawn((
            Client,
            RawClient,
            LocalAddr(local_addr),
            PeerAddr(boot.server_addr),
            ReplicationSender,
            ReplicationReceiver,
            WebSocketClientIo::from_url(ClientConfig::default(), boot.ws_url.clone()),
        ))
        .id();
    commands.trigger(Connect { entity });
}

fn configure_input_delay(mut commands: Commands) {
    commands.insert_resource(
        InputTimelineConfig::default().with_input_delay(InputDelayConfig::no_input_delay()),
    );
}

fn handle_controlled_spawn(trigger: On<Add<Controlled>>, mut commands: Commands) {
    commands
        .entity(trigger.entity)
        .insert(InputMarker::<PlayerInput>::default());
}

fn buffer_input(
    mut query: Query<&mut ActionState<PlayerInput>, With<InputMarker<PlayerInput>>>,
    desired: Res<DesiredInput>,
) {
    let Ok(mut action) = query.single_mut() else {
        return;
    };
    action.0 = desired.0.lock().unwrap().clone();
}

fn predict_movement(
    world: Res<ClientWorld>,
    mut query: Query<(&mut Position, &ActionState<PlayerInput>, &PlayerVitals), With<Predicted>>,
) {
    for (mut position, input, vitals) in &mut query {
        if vitals.alive {
            apply_player_input(&world.0, &mut position, &input.0);
        }
    }
}

fn send_auth_when_connected(
    mut auth: ResMut<ClientAuth>,
    connected: Query<(), (With<Client>, With<Connected>)>,
    mut senders: Query<&mut MessageSender<AuthRequest>, With<Client>>,
    probe: Res<ProbeHandle>,
) {
    if connected.single().is_err() {
        return;
    }
    probe.0.lock().unwrap().connected = true;
    if auth.sent {
        return;
    }
    if let Ok(mut sender) = senders.single_mut() {
        sender.send::<GameChannel>(AuthRequest {
            ticket: auth.ticket.clone(),
            character_id: auth.character_id.clone(),
        });
        auth.sent = true;
    }
}

fn receive_auth(
    mut receivers: Query<&mut MessageReceiver<AuthResult>, With<Client>>,
    probe: Res<ProbeHandle>,
) {
    for mut receiver in &mut receivers {
        for message in receiver.receive() {
            probe.0.lock().unwrap().auth = Some(message);
        }
    }
}

fn receive_events(
    mut receivers: Query<&mut MessageReceiver<GameEvent>, With<Client>>,
    probe: Res<ProbeHandle>,
) {
    for mut receiver in &mut receivers {
        for message in receiver.receive() {
            if let GameEvent::Progress {
                character_id,
                progress,
            } = message
            {
                let mut probe = probe.0.lock().unwrap();
                probe.progress_owners.insert(character_id);
                probe.progress = Some(progress);
            }
        }
    }
}

#[allow(clippy::type_complexity)]
fn record_probe(
    probe: Res<ProbeHandle>,
    timeline_sync: Option<Res<LocalTimelineSync>>,
    local: Query<(&Position, &PlayerVitals), With<Predicted>>,
    players: Query<(&PlayerIdentity, &Position), Or<(With<Predicted>, With<Interpolated>)>>,
    mobs: Query<(&Position, &MobHealth)>,
    nodes: Query<&NodeReady>,
) {
    let mut guard = probe.0.lock().unwrap();
    guard.timeline_synced = timeline_sync.is_some_and(|sync| sync.is_synced());
    guard.local = None;

    for (position, _) in &local {
        guard.local = Some(*position);
    }
    guard.players = players
        .iter()
        .map(|(identity, position)| (identity.name.clone(), position.x, position.z))
        .collect();
    guard.mobs = mobs
        .iter()
        .map(|(position, health)| (position.x, position.z, health.hp, health.alive))
        .collect();
    guard.nodes_ready = nodes.iter().filter(|ready| ready.0).count();
}

async fn wait_until<F>(probe: &Arc<Mutex<ClientProbe>>, timeout: Duration, predicate: F) -> bool
where
    F: Fn(&ClientProbe) -> bool,
{
    let started = Instant::now();
    loop {
        if predicate(&probe.lock().unwrap()) {
            return true;
        }
        if started.elapsed() > timeout {
            return false;
        }
        tokio::time::sleep(Duration::from_millis(40)).await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn authenticates_moves_persists_and_rejects_reused_ticket() {
    let surreal = SurrealConfig::memory();
    let store = Store::connect(&surreal).await.unwrap();
    store.apply_schema().await.unwrap();
    seed_account(&store, 777, "Toph", &[("char-1", "Asta", "warrior")]).await;
    let (http_port, ws_port) = (free_port(), free_port());
    let config = Arc::new(GameConfig::test(surreal.clone(), http_port, ws_port));
    let _server = start_server(store.clone(), config.clone()).await;
    let (ticket, _) = issue_game_ticket(DEV_GAME_TICKET_KEY, 777, &config.server_id, 120).unwrap();
    let ws_url = format!("ws://127.0.0.1:{http_port}/ws");
    let client = start_client(ws_url.clone(), ticket.clone(), "char-1".into());

    assert!(
        wait_until(&client.probe, Duration::from_secs(25), |probe| {
            matches!(probe.auth, Some(AuthResult::Ok(_)))
                && probe.local.is_some()
                && probe.timeline_synced
        })
        .await,
        "client did not authenticate: {:?}",
        client.probe.lock().unwrap()
    );
    let start = client.probe.lock().unwrap().local.unwrap();
    assert!(
        wait_until(&client.probe, Duration::from_secs(5), |probe| {
            probe.players.len() == 1 && probe.mobs.len() == 6 && probe.nodes_ready == 6
        })
        .await,
        "world entities were not replicated: {:?}",
        client.probe.lock().unwrap()
    );

    client.input.lock().unwrap().x = 1;
    assert!(
        wait_until(&client.probe, Duration::from_secs(5), |probe| {
            probe
                .local
                .is_some_and(|position| position.x > start.x + 0.8)
        })
        .await,
        "player did not move: {:?}",
        client.probe.lock().unwrap().local
    );
    client.input.lock().unwrap().x = 0;

    let mut persisted = false;
    for _ in 0..80 {
        if let Some(saved) = store.load_character_position("char-1").await.unwrap()
            && saved.x > 0.5
        {
            persisted = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert!(persisted, "character position was not persisted");

    let reused = start_client(ws_url, ticket, "char-1".into());
    assert!(
        wait_until(&reused.probe, Duration::from_secs(20), |probe| {
            matches!(
                &probe.auth,
                Some(AuthResult::Error { code }) if code == "ticket_already_used"
            )
        })
        .await,
        "reused ticket was not rejected: {:?}",
        reused.probe.lock().unwrap()
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn invalid_ticket_is_rejected_before_world_entry() {
    let surreal = SurrealConfig::memory();
    let store = Store::connect(&surreal).await.unwrap();
    store.apply_schema().await.unwrap();
    seed_account(&store, 779, "Toph", &[("char-2", "Bela", "warrior")]).await;
    let (http_port, ws_port) = (free_port(), free_port());
    let config = Arc::new(GameConfig::test(surreal.clone(), http_port, ws_port));
    let _server = start_server(store.clone(), config).await;
    let client = start_client(
        format!("ws://127.0.0.1:{http_port}/ws"),
        "not-a-ticket".into(),
        "char-2".into(),
    );
    assert!(
        wait_until(&client.probe, Duration::from_secs(20), |probe| {
            matches!(
                &probe.auth,
                Some(AuthResult::Error { code }) if code == "invalid_game_ticket"
            )
        })
        .await,
        "invalid ticket was not rejected: {:?}",
        client.probe.lock().unwrap()
    );
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(
        client.probe.lock().unwrap().local.is_none(),
        "invalid ticket must not spawn a player"
    );
    let probe = client.probe.lock().unwrap();
    assert!(probe.mobs.is_empty() && probe.nodes_ready == 0 && probe.progress.is_none());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn two_clients_see_each_other_move() {
    let surreal = SurrealConfig::memory();
    let store = Store::connect(&surreal).await.unwrap();
    store.apply_schema().await.unwrap();
    seed_account(
        &store,
        780,
        "Toph",
        &[("char-a", "Asta", "warrior"), ("char-b", "Bela", "warrior")],
    )
    .await;
    let (http_port, ws_port) = (free_port(), free_port());
    let config = Arc::new(GameConfig::test(surreal.clone(), http_port, ws_port));
    let _server = start_server(store.clone(), config.clone()).await;
    let (ticket_a, _) =
        issue_game_ticket(DEV_GAME_TICKET_KEY, 780, &config.server_id, 120).unwrap();
    let (ticket_b, _) =
        issue_game_ticket(DEV_GAME_TICKET_KEY, 780, &config.server_id, 120).unwrap();
    let ws_url = format!("ws://127.0.0.1:{http_port}/ws");
    let client_a = start_client(ws_url.clone(), ticket_a, "char-a".into());
    let client_b = start_client(ws_url, ticket_b, "char-b".into());

    for client in [&client_a, &client_b] {
        assert!(
            wait_until(&client.probe, Duration::from_secs(25), |probe| {
                matches!(probe.auth, Some(AuthResult::Ok(_)))
                    && probe.local.is_some()
                    && probe.timeline_synced
                    && probe.players.len() == 2
                    && probe.progress.is_some()
            })
            .await,
            "client did not enter shared world: {:?}",
            client.probe.lock().unwrap()
        );
    }
    let bela_start = client_b
        .probe
        .lock()
        .unwrap()
        .players
        .iter()
        .find(|(name, _, _)| name == "Bela")
        .map(|(_, _, z)| *z)
        .unwrap();
    client_b.input.lock().unwrap().z = -1;
    assert!(
        wait_until(&client_a.probe, Duration::from_secs(5), |probe| {
            probe
                .players
                .iter()
                .find(|(name, _, _)| name == "Bela")
                .is_some_and(|(_, _, z)| *z < bela_start - 0.8)
        })
        .await,
        "remote player movement was not replicated: {:?}",
        client_a.probe.lock().unwrap().players
    );
    client_b.input.lock().unwrap().z = 0;
    for (client, id) in [(&client_a, "char-a"), (&client_b, "char-b")] {
        let probe = client.probe.lock().unwrap();
        assert_eq!(
            probe.progress_owners,
            std::collections::HashSet::from([id.to_string()])
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn gather_attack_loot_and_persist_progress() {
    let surreal = SurrealConfig::memory();
    let store = Store::connect(&surreal).await.unwrap();
    store.apply_schema().await.unwrap();
    seed_account(&store, 781, "Toph", &[("char-c", "Cora", "warrior")]).await;
    let world = WorldMap::solmar();
    // Between the crystal at (4.5, 23) and the mob at (0, 25): both are in
    // interaction/melee range and the loot drop is within pickup range too.
    let start = world.resolve_collision(Position::new(2.5, 24.0), 0.42);
    store
        .save_character_position(
            "char-c",
            "solmar",
            f64::from(start.x),
            f64::from(start.z),
            &toph_game::persist::now_rfc3339(),
        )
        .await
        .unwrap();
    let (http_port, ws_port) = (free_port(), free_port());
    let config = Arc::new(GameConfig::test(surreal.clone(), http_port, ws_port));
    let _server = start_server(store.clone(), config.clone()).await;
    let (ticket, _) = issue_game_ticket(DEV_GAME_TICKET_KEY, 781, &config.server_id, 120).unwrap();
    let client = start_client(
        format!("ws://127.0.0.1:{http_port}/ws"),
        ticket,
        "char-c".into(),
    );
    assert!(
        wait_until(&client.probe, Duration::from_secs(25), |probe| {
            matches!(probe.auth, Some(AuthResult::Ok(_)))
                && probe.local.is_some()
                && probe.timeline_synced
                && probe.mobs.len() == 6
                && probe.nodes_ready == 6
        })
        .await,
        "client did not enter world: {:?}",
        client.probe.lock().unwrap()
    );

    // Gather the crystal node.
    {
        let mut input = client.input.lock().unwrap();
        input.interact = true;
    }
    tokio::time::sleep(Duration::from_millis(80)).await;
    client.input.lock().unwrap().interact = false;
    assert!(
        wait_until(&client.probe, Duration::from_secs(4), |probe| {
            probe.nodes_ready == 5
                && probe
                    .progress
                    .as_ref()
                    .is_some_and(|vitals| vitals.crystals >= 2 && vitals.xp >= 15)
        })
        .await,
        "crystal node was not gathered: {:?}",
        client.probe.lock().unwrap()
    );
    let after_gather = client.probe.lock().unwrap().progress.unwrap();

    // Kill the nearest mob with repeated attacks.
    let mut killed = false;
    for _ in 0..20 {
        client.input.lock().unwrap().attack = true;
        tokio::time::sleep(Duration::from_millis(70)).await;
        client.input.lock().unwrap().attack = false;
        tokio::time::sleep(Duration::from_millis(700)).await;
        let probe = client.probe.lock().unwrap();
        if probe.mobs.iter().any(|(_, _, _, alive)| !alive) {
            killed = true;
            break;
        }
    }
    assert!(
        killed,
        "mob was not killed by attacks: {:?}",
        client.probe.lock().unwrap().mobs
    );

    // Pick up the loot dropped by the mob.
    client.input.lock().unwrap().interact = true;
    tokio::time::sleep(Duration::from_millis(80)).await;
    client.input.lock().unwrap().interact = false;
    assert!(
        wait_until(&client.probe, Duration::from_secs(4), |probe| {
            probe.progress.as_ref().is_some_and(|vitals| {
                vitals.xp > after_gather.xp || vitals.crystals > after_gather.crystals
            })
        })
        .await,
        "loot did not update vitals: {:?}",
        client.probe.lock().unwrap().progress
    );

    let mut persisted = false;
    for _ in 0..80 {
        let character = store
            .find_character_for_account(781, "char-c")
            .await
            .unwrap()
            .unwrap();
        if character.xp > 0 || character.crystals > 0 {
            persisted = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert!(
        persisted,
        "combat/loot progress was not persisted in SurrealDB"
    );
}

use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener as StdTcpListener, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use bevy::prelude::*;
use lightyear::prelude::client::input::InputSystems;
use lightyear::prelude::client::*;
use lightyear::prelude::input::native::{ActionState, InputMarker};
use lightyear::prelude::*;
use lightyear::webtransport::client::WebTransportClientIo;
use lightyear::webtransport::prelude::Identity;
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

fn test_config(surreal: SurrealConfig) -> Arc<GameConfig> {
    let port = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let identity = Identity::self_signed(["localhost", "127.0.0.1"]).unwrap();
    Arc::new(GameConfig::test(surreal, free_port(), port, identity))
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
    boot: ClientBoot,
    _store: Store,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
    http_task: tokio::task::JoinHandle<()>,
    worker: Option<tokio::task::JoinHandle<()>>,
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
    let ready = config.ready.clone();
    let boot = ClientBoot {
        degraded: false,
        server_addr: config.transport_addr,
        digest: hex::encode(
            config.identity.certificate_chain().as_ref()[0]
                .hash()
                .as_ref(),
        ),
    };
    let (persistence_tx, persistence_rx) = tokio::sync::mpsc::channel(32);
    let worker = spawn_persistence_worker(store.clone(), persistence_rx, &config)
        .await
        .unwrap();
    let listener = TcpListener::bind(&config.bind_addr).await.unwrap();
    let router = http::router(store.clone(), ready.clone());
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
    let deadline = Instant::now() + Duration::from_secs(10);
    while !ready.load(Ordering::Acquire) {
        assert!(Instant::now() < deadline, "QUIC listener did not start");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    ServerHarness {
        boot,
        _store: store,
        stop,
        thread: Some(thread),
        http_task,
        worker: Some(worker),
    }
}

#[derive(Clone, Debug, Default)]
struct ClientProbe {
    inbound: u64,
    rtt_us: u64,
    peak_us: u32,
    request: Option<toph_game_protocol::TownRequest>,
    town: Option<toph_game_protocol::TownView>,
    party: Vec<String>,
    party_updates: usize,
    invitation: String,
    connected: bool,
    timeline_synced: bool,
    auth: Option<AuthResult>,
    local: Option<Position>,
    progress: Option<PlayerProgress>,
    progress_owners: std::collections::HashSet<String>,
    players: Vec<(String, f32, f32)>,
    mobs: Vec<(f32, f32, i32, bool)>,
    nodes_ready: usize,
    measured_hz: u32,
    last_timing: Option<Instant>,
    dealt: bool,
    denied: bool,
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
    degraded: bool,
    digest: String,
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
    boot: ClientBoot,
) -> App {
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
    app.insert_resource(boot);
    app.add_systems(Startup, client_startup);
    app.add_systems(Update, send_request);
    app.add_systems(
        PreUpdate,
        measure_bytes
            .after(LinkSystems::Receive)
            .before(lightyear::transport::plugin::TransportSystems::Receive),
    );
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

fn start_client(boot: ClientBoot, ticket: String, character_id: String) -> ClientHarness {
    let probe = Arc::new(Mutex::new(ClientProbe::default()));
    let input = Arc::new(Mutex::new(PlayerInput::default()));
    let stop = Arc::new(AtomicBool::new(false));
    let thread_stop = stop.clone();
    let thread_probe = probe.clone();
    let thread_input = input.clone();
    let thread = std::thread::spawn(move || {
        let mut app = build_client_app(thread_probe, thread_input, ticket, character_id, boot);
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
            PingManager::new(PingConfig {
                ping_interval: Duration::from_millis(500),
            }),
            ReplicationSender,
            ReplicationReceiver,
            WebTransportClientIo {
                target: None,
                certificate_digest: boot.digest.clone(),
            },
        ))
        .id();
    if boot.degraded {
        commands.entity(entity).insert(
            Link::default().with_conditioner(RecvLinkConditioner::new(
                LinkConditionerConfig::default()
                    .with_incoming_latency(Duration::from_millis(45))
                    .with_incoming_jitter(Duration::from_millis(12))
                    .with_fixed_loss(0.02),
            )),
        );
    }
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
            apply_player_input(&world.0, &mut position, &input.0, vitals.level);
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
            if let GameEvent::Notice { ref text, .. } = message {
                let mut p = probe.0.lock().unwrap();
                p.dealt |= text.starts_with("PvP +");
                p.denied |= text.starts_with("Nenhum alvo de PvP");
            }
            if let GameEvent::Town(ref view) = message {
                probe.0.lock().unwrap().town = Some(view.clone());
            }
            if let GameEvent::Party {
                ref members,
                ref invitation,
            } = message
            {
                let mut p = probe.0.lock().unwrap();
                p.party_updates += 1;
                p.party = members.clone();
                p.invitation = invitation.clone();
            }
            if let GameEvent::Timing { hz, peak_us } = message {
                probe.0.lock().unwrap().last_timing = Some(Instant::now());
                probe.0.lock().unwrap().peak_us = peak_us;
                probe.0.lock().unwrap().measured_hz = hz;
            }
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
    pings: Query<&PingManager, With<Client>>,
) {
    let mut guard = probe.0.lock().unwrap();
    guard.timeline_synced = timeline_sync.is_some_and(|sync| sync.is_synced());
    if let Ok(ping) = pings.single() {
        guard.rtt_us = ping.rtt().as_micros() as u64;
    }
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
    let config = test_config(surreal.clone());
    let server = start_server(store.clone(), config.clone()).await;
    let (ticket, _) = issue_game_ticket(DEV_GAME_TICKET_KEY, 777, &config.server_id, 120).unwrap();
    let boot = server.boot.clone();
    let client = start_client(boot.clone(), ticket.clone(), "char-1".into());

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

    let reused = start_client(boot, ticket, "char-1".into());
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
async fn simultaneous_logins_admit_only_one_session_per_character() {
    let surreal = SurrealConfig::memory();
    let store = Store::connect(&surreal).await.unwrap();
    store.apply_schema().await.unwrap();
    seed_account(&store, 778, "Twin", &[("twin", "Twin", "warrior")]).await;
    let config = test_config(surreal);
    let server = start_server(store, config.clone()).await;
    let clients = [0, 1].map(|_| {
        let (ticket, _) =
            issue_game_ticket(DEV_GAME_TICKET_KEY, 778, &config.server_id, 120).unwrap();
        start_client(server.boot.clone(), ticket, "twin".into())
    });
    let mut admitted = 0;
    for client in &clients {
        assert!(wait_until(&client.probe, Duration::from_secs(25), |p| p.auth.is_some()).await);
        let probe = client.probe.lock().unwrap();
        match probe.auth.as_ref().unwrap() {
            AuthResult::Ok(_) => admitted += 1,
            AuthResult::Error { code } => {
                assert_eq!(code, "already_playing");
                assert!(probe.local.is_none() && probe.progress.is_none());
            }
        }
    }
    assert_eq!(admitted, 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn invalid_ticket_is_rejected_before_world_entry() {
    let surreal = SurrealConfig::memory();
    let store = Store::connect(&surreal).await.unwrap();
    store.apply_schema().await.unwrap();
    seed_account(&store, 779, "Toph", &[("char-2", "Bela", "warrior")]).await;
    let config = test_config(surreal.clone());
    let server = start_server(store.clone(), config).await;
    let client = start_client(server.boot.clone(), "not-a-ticket".into(), "char-2".into());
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
    let config = test_config(surreal.clone());
    let server = start_server(store.clone(), config.clone()).await;
    let (ticket_a, _) =
        issue_game_ticket(DEV_GAME_TICKET_KEY, 780, &config.server_id, 120).unwrap();
    let (ticket_b, _) =
        issue_game_ticket(DEV_GAME_TICKET_KEY, 780, &config.server_id, 120).unwrap();
    let boot = server.boot.clone();
    let client_a = start_client(boot.clone(), ticket_a, "char-a".into());
    let client_b = start_client(boot, ticket_b, "char-b".into());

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
    let config = test_config(surreal.clone());
    let server = start_server(store.clone(), config.clone()).await;
    let (ticket, _) = issue_game_ticket(DEV_GAME_TICKET_KEY, 781, &config.server_id, 120).unwrap();
    let client = start_client(server.boot.clone(), ticket, "char-c".into());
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

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn simultaneous_gather_is_independent_across_realms() {
    use toph_persistence::models::{AuditRecord, RealmRecord};
    let surreal = SurrealConfig::memory();
    let store = Store::connect(&surreal).await.unwrap();
    store.apply_schema().await.unwrap();
    let now = toph_game::persist::now_rfc3339();
    store
        .create_realm(
            RealmRecord {
                server_id: "beta".into(),
                name: "Beta".into(),
                normalized_name: "beta".into(),
                region: "BR".into(),
            },
            AuditRecord {
                audit_id: 1,
                administrator_account_id: 1,
                action: "test".into(),
                target: "beta".into(),
                details: "test".into(),
                created_at: now.clone(),
            },
        )
        .await
        .unwrap();
    seed_account(
        &store,
        782,
        "Tester",
        &[
            ("char-d", "Dora", "warrior"),
            ("char-e", "Elena", "warrior"),
        ],
    )
    .await;
    for id in ["char-d", "beta:char-e"] {
        store
            .save_character_position(id, "solmar", 7.5, 6., &now)
            .await
            .unwrap();
    }
    let dir = std::env::temp_dir().join(format!("toph-{}-restart", uuid::Uuid::new_v4()));
    let mut config = test_config(surreal);
    Arc::make_mut(&mut config).journal = Some(dir.clone());
    let mut server = start_server(store.clone(), config.clone()).await;
    let join = |realm: &str, id: &str| {
        let (ticket, _) = issue_game_ticket(DEV_GAME_TICKET_KEY, 782, realm, 120).unwrap();
        start_client(server.boot.clone(), ticket, id.into())
    };
    let a = join(&config.server_id, "char-d");
    let b = join("beta", "char-e");
    for c in [&a, &b] {
        assert!(
            wait_until(&c.probe, Duration::from_secs(25), |p| p.timeline_synced
                && p.local.is_some()
                && p.measured_hz > 0
                && p.nodes_ready == 6
                && p.players.len() == 1)
            .await,
            "{:?}",
            c.probe.lock().unwrap()
        );
    }
    for c in [&a, &b] {
        c.input.lock().unwrap().interact = true;
    }
    tokio::time::sleep(Duration::from_millis(120)).await;
    for c in [&a, &b] {
        c.input.lock().unwrap().interact = false;
        assert!(
            wait_until(&c.probe, Duration::from_secs(5), |p| p.players.len() == 1
                && p.nodes_ready == 5
                && p.progress.is_some_and(|s| s.xp == 15))
            .await,
            "{:?}",
            c.probe.lock().unwrap()
        );
    }
    assert!(
        store
            .load_character_position("char-e")
            .await
            .unwrap()
            .is_none()
    );
    for _ in 0..100 {
        if store
            .find_character_for_account(782, "char-d")
            .await
            .unwrap()
            .unwrap()
            .xp
            == 15
        {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    drop(a);
    drop(b);
    let worker = server.worker.take().unwrap();
    drop(server);
    worker.await.unwrap();
    let mut next = test_config(SurrealConfig::memory());
    Arc::make_mut(&mut next).journal = Some(dir.clone());
    let mut restarted = start_server(store.clone(), next).await;
    let (fresh, _) = issue_game_ticket(DEV_GAME_TICKET_KEY, 782, "beta", 120).unwrap();
    let moved = start_client(restarted.boot.clone(), fresh, "char-d".into());
    assert!(
        wait_until(&moved.probe, Duration::from_secs(20), |p| p.timeline_synced
            && p.progress.is_some_and(|bag| bag.xp == 15)
            && p.local.is_some_and(|pos| (pos.x - 7.5).abs() > 1.))
        .await,
        "realm-specific position and shared XP after restart: {:?}",
        moved.probe.lock().unwrap()
    );
    drop(moved);
    let worker = restarted.worker.take().unwrap();
    drop(restarted);
    worker.await.unwrap();
    std::fs::remove_dir_all(dir).unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn only_one_player_can_harvest_a_shared_node() {
    let surreal = SurrealConfig::memory();
    let store = Store::connect(&surreal).await.unwrap();
    store.apply_schema().await.unwrap();
    seed_account(
        &store,
        783,
        "Gatherers",
        &[("d", "Dara", "archer"), ("e", "Enna", "warrior")],
    )
    .await;
    let config = test_config(surreal);
    let server = start_server(store.clone(), config.clone()).await;
    let mut clients = Vec::new();
    for id in ["d", "e"] {
        store
            .save_character_position(id, "solmar", 7.5, 6., &toph_game::persist::now_rfc3339())
            .await
            .unwrap();
        let (ticket, _) =
            issue_game_ticket(DEV_GAME_TICKET_KEY, 783, &config.server_id, 120).unwrap();
        clients.push(start_client(server.boot.clone(), ticket, id.into()));
    }
    for client in &clients {
        assert!(
            wait_until(&client.probe, Duration::from_secs(20), |p| p
                .timeline_synced
                && p.players.len() == 2
                && p.nodes_ready == 6
                && p.progress.is_some())
            .await
        );
    }
    for client in &clients {
        client.input.lock().unwrap().interact = true;
    }
    for client in &clients {
        assert!(
            wait_until(&client.probe, Duration::from_secs(5), |p| p.nodes_ready
                == 5)
            .await
        );
        client.input.lock().unwrap().interact = false;
    }
    // Wait for both reliable progress and the periodic save after the race.
    for _ in 0..100 {
        let mut total = 0;
        for id in ["d", "e"] {
            total += store
                .find_character_for_account(783, id)
                .await
                .unwrap()
                .unwrap()
                .xp;
        }
        if total > 0 {
            assert_eq!(total, 15);
            let xp: i64 = clients
                .iter()
                .map(|c| c.probe.lock().unwrap().progress.unwrap().xp)
                .sum();
            if xp > 0 {
                assert_eq!(xp, 15);
                return;
            }
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("missing harvest checkpoint");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn untrusted_certificate_does_not_admit_the_player() {
    let surreal = SurrealConfig::memory();
    let store = Store::connect(&surreal).await.unwrap();
    store.apply_schema().await.unwrap();
    seed_account(&store, 783, "Tester", &[("char-f", "Flora", "warrior")]).await;
    let config = test_config(surreal);
    let server = start_server(store, config.clone()).await;
    let (ticket, _) = issue_game_ticket(DEV_GAME_TICKET_KEY, 783, &config.server_id, 120).unwrap();
    let mut wrong = server.boot.clone();
    wrong.digest = "00".repeat(32);
    let rejected = start_client(wrong, ticket.clone(), "char-f".into());
    tokio::time::sleep(Duration::from_secs(2)).await;
    {
        let p = rejected.probe.lock().unwrap();
        assert!(p.auth.is_none() && p.players.is_empty() && p.progress.is_none());
    }
    drop(rejected);
    let accepted = start_client(server.boot.clone(), ticket, "char-f".into());
    assert!(
        wait_until(&accepted.probe, Duration::from_secs(20), |p| matches!(
            p.auth,
            Some(AuthResult::Ok(_))
        ))
        .await
    );
}

fn measure_bytes(probe: Res<ProbeHandle>, mut links: Query<&mut Link, With<Client>>) {
    for mut link in &mut links {
        let mut total = 0;
        // Preserve FIFO order and do not condition the same packet twice.
        for _ in 0..link.recv.len() {
            let packet = link.recv.pop().unwrap();
            total += packet.len() as u64;
            link.recv.push_raw(packet);
        }
        probe.0.lock().unwrap().inbound += total;
    }
}
fn send_request(
    probe: Res<ProbeHandle>,
    mut senders: Query<&mut MessageSender<toph_game_protocol::TownRequest>, With<Client>>,
) {
    if let Ok(mut sender) = senders.single_mut()
        && let Some(command) = probe.0.lock().unwrap().request.take()
    {
        sender.send::<GameChannel>(command);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn party_invitation_and_equipment_over_webtransport() {
    use toph_game_protocol::TownRequest;
    let surreal = SurrealConfig::memory();
    let store = Store::connect(&surreal).await.unwrap();
    store.apply_schema().await.unwrap();
    seed_account(
        &store,
        881,
        "TestTown",
        &[
            ("a", "Alma", "archer"),
            ("b", "Bent", "priest"),
            ("c", "Cora", "warrior"),
        ],
    )
    .await;
    let config = test_config(surreal);
    let server = start_server(store.clone(), config.clone()).await;
    let connect = |id: &str| {
        let (ticket, _) =
            issue_game_ticket(DEV_GAME_TICKET_KEY, 881, &config.server_id, 120).unwrap();
        start_client(server.boot.clone(), ticket, id.into())
    };
    let a = connect("a");
    let b = connect("b");
    let observer = connect("c");
    let timeout = Duration::from_secs(20);
    for c in [&a, &b, &observer] {
        assert!(
            wait_until(&c.probe, timeout, |p| p.players.len() == 3
                && p.timeline_synced)
            .await
        );
    }
    a.probe.lock().unwrap().request = Some(TownRequest::Invite {
        character: "b".into(),
        clan: false,
    });
    assert!(wait_until(&b.probe, timeout, |p| !p.invitation.is_empty()).await);
    b.probe.lock().unwrap().request = Some(TownRequest::Accept);
    assert!(wait_until(&a.probe, timeout, |p| p.party.len() == 2).await);
    tokio::time::sleep(Duration::from_millis(300)).await;
    a.probe.lock().unwrap().request = Some(TownRequest::ToggleCharm);
    assert!(
        wait_until(&a.probe, timeout, |p| p
            .town
            .as_ref()
            .is_some_and(|v| v.charm))
        .await
    );
    let sheet = a.probe.lock().unwrap().town.clone().unwrap().sheet;
    assert_eq!(sheet.level, 1);
    assert!(!sheet.skill.is_empty() && sheet.physical_defense >= 5);
    assert!(store.wallet("a").await.unwrap().charm);
    assert!(!store.wallet("b").await.unwrap().charm);
    assert!(b.probe.lock().unwrap().town.is_none());
    b.probe.lock().unwrap().request = Some(TownRequest::LeaveParty);
    assert!(
        wait_until(&b.probe, timeout, |p| p.party.is_empty()
            && p.party_updates >= 3)
        .await
    );
    assert!(wait_until(&a.probe, timeout, |p| p.party.len() == 1).await);
    assert_eq!(observer.probe.lock().unwrap().party_updates, 0);
    assert!(sheet.effect.contains("físico"));
    assert!(sheet.potion_heal > 0 && sheet.charm_defense == 5);
    use toph_game_protocol::{ClanAction, ClanRank};
    let delay = Duration::from_millis(350);
    tokio::time::sleep(delay).await;
    a.probe.lock().unwrap().request = Some(TownRequest::FoundClan);
    assert!(
        wait_until(&a.probe, timeout, |p| p
            .town
            .as_ref()
            .is_some_and(|v| v.rank == ClanRank::Leader))
        .await
    );
    let clan = a.probe.lock().unwrap().town.as_ref().unwrap().clan.clone();
    tokio::time::sleep(delay).await;
    a.probe.lock().unwrap().request = Some(TownRequest::Invite {
        character: "b".into(),
        clan: true,
    });
    assert!(wait_until(&b.probe, timeout, |p| p.invitation.contains("clã")).await);
    b.probe.lock().unwrap().request = Some(TownRequest::Accept);
    assert!(
        wait_until(&b.probe, timeout, |p| p
            .town
            .as_ref()
            .is_some_and(|v| v.clan == clan))
        .await
    );
    a.probe.lock().unwrap().request = Some(TownRequest::ManageClan {
        clan: clan.clone(),
        character: "b".into(),
        action: ClanAction::Promote,
    });
    assert!(
        wait_until(&a.probe, timeout, |p| p.town.as_ref().is_some_and(|v| v
            .peers
            .iter()
            .any(|m| m.rank == ClanRank::Officer)))
        .await
    );
    b.probe.lock().unwrap().request = Some(TownRequest::Invite {
        character: "c".into(),
        clan: true,
    });
    assert!(wait_until(&observer.probe, timeout, |p| p.invitation.contains("clã")).await);
    observer.probe.lock().unwrap().request = Some(TownRequest::Accept);
    assert!(
        wait_until(&observer.probe, timeout, |p| p
            .town
            .as_ref()
            .is_some_and(|v| v.clan == clan))
        .await
    );
    tokio::time::sleep(delay).await;
    b.probe.lock().unwrap().request = Some(TownRequest::ManageClan {
        clan,
        character: "c".into(),
        action: ClanAction::Remove,
    });
    assert!(
        wait_until(&b.probe, timeout, |p| p
            .town
            .as_ref()
            .is_some_and(|v| v.message == "Membro removido"))
        .await
    );
    assert!(store.wallet("c").await.unwrap().clan.is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "manual load and soak test with real QUIC connections"]
async fn load_solmar() {
    let bots = std::env::var("TOPH_BOTS")
        .ok()
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(8)
        .clamp(2, 64);
    let seconds = std::env::var("TOPH_SECONDS")
        .ok()
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(60)
        .max(5);
    let dispersed = std::env::var_os("TOPH_SPREAD").is_some();
    let surreal = SurrealConfig::memory();
    let store = Store::connect(&surreal).await.unwrap();
    store.apply_schema().await.unwrap();
    let config = test_config(surreal);
    let server = start_server(store.clone(), config.clone()).await;
    let mut clients = Vec::new();
    for i in 0..bots {
        let id = format!("bot{i}");
        let account = 2000 + i as i64;
        let name = format!("Tester{i}");
        seed_account(&store, account, &name, &[(&id, &name, "archer")]).await;
        if dispersed {
            let angle = std::f64::consts::TAU * i as f64 / bots as f64;
            store
                .save_character_position(
                    &id,
                    "solmar",
                    angle.cos() * 34.,
                    angle.sin() * 34.,
                    &toph_game::persist::now_rfc3339(),
                )
                .await
                .unwrap();
        }
        let (ticket, _) =
            issue_game_ticket(DEV_GAME_TICKET_KEY, account, &config.server_id, 120).unwrap();
        let mut boot = server.boot.clone();
        boot.degraded = i % 2 == 0;
        clients.push(start_client(boot, ticket, id));
    }
    for c in &clients {
        assert!(
            wait_until(&c.probe, Duration::from_secs(25), |p| p.timeline_synced
                && p.local.is_some()
                && p.measured_hz > 0)
            .await
        );
        c.probe.lock().unwrap().inbound = 0;
    }
    let mut hz = Vec::new();
    let mut peaks = Vec::new();
    let mut rtt = [Vec::new(), Vec::new()];
    let mut visible = 0;
    for second in 0..seconds {
        for (i, c) in clients.iter().enumerate() {
            c.input.lock().unwrap().x = if (second + i as u64).is_multiple_of(2) {
                1
            } else {
                -1
            };
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
        for (index, c) in clients.iter().enumerate() {
            let p = c.probe.lock().unwrap();
            assert!(
                p.connected
                    && p.local.is_some()
                    && p.last_timing
                        .is_some_and(|stamp| stamp.elapsed() < Duration::from_secs(5))
            );
            hz.push(p.measured_hz);
            peaks.push(p.peak_us);
            if p.rtt_us > 0 {
                rtt[index % 2].push(p.rtt_us);
            }
            visible += p.players.len();
        }
    }
    let bytes = clients
        .iter()
        .map(|c| c.probe.lock().unwrap().inbound)
        .sum::<u64>();
    hz.sort_unstable();
    peaks.sort_unstable();
    let peak = peaks.last().unwrap();
    let percentile = |n: usize, percent: usize| (n * percent).div_ceil(100) - 1;
    println!(
        "window_peak_us p50={} p95={} p99={}",
        peaks[percentile(peaks.len(), 50)],
        peaks[percentile(peaks.len(), 95)],
        peaks[percentile(peaks.len(), 99)]
    );
    for (name, mut samples) in ["conditioned", "local"].into_iter().zip(rtt) {
        assert!(!samples.is_empty(), "no RTT samples for {name}");
        samples.sort_unstable();
        let p = |percent| samples[percentile(samples.len(), percent)];
        println!("rtt_us {name} p50={} p95={} p99={}", p(50), p(95), p(99));
    }
    println!(
        "bots={bots} spread={dispersed} seconds={seconds} median_hz={} min_hz={} peak_us={peak} inbound_Bps_per_client={} visible_mean={:.1}",
        hz[hz.len() / 2],
        hz[0],
        bytes / seconds / bots as u64,
        visible as f64 / hz.len() as f64
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn peaceful_flyer_can_only_retaliate_after_hostile_action() {
    let surreal = SurrealConfig::memory();
    let store = Store::connect(&surreal).await.unwrap();
    store.apply_schema().await.unwrap();
    seed_account(
        &store,
        880,
        "Sky",
        &[("sky-a", "Alice", "archer"), ("sky-b", "Beto", "archer")],
    )
    .await;
    let config = test_config(surreal);
    let server = start_server(store.clone(), config.clone()).await;
    let mut flyers = Vec::new();
    for (id, x) in [("sky-a", 21.), ("sky-b", 22.)] {
        store
            .save_progress(
                id,
                toph_persistence::models::Progress {
                    level: 20,
                    hp_percent: 100,
                    mana_percent: 100,
                    crystals: 0,
                    potions: 1,
                    xp: 0,
                },
            )
            .await
            .unwrap();
        store
            .save_character_position(id, "solmar", x, 0., &toph_game::persist::now_rfc3339())
            .await
            .unwrap();
        let (ticket, _) =
            issue_game_ticket(DEV_GAME_TICKET_KEY, 880, &config.server_id, 120).unwrap();
        flyers.push(start_client(server.boot.clone(), ticket, id.into()));
    }
    let timeout = Duration::from_secs(20);
    for c in &flyers {
        assert!(
            wait_until(&c.probe, timeout, |p| p.timeline_synced
                && p.players.len() == 2)
            .await
        );
        let mut i = c.input.lock().unwrap();
        i.mount = true;
        i.climb = 1;
    }
    for c in &flyers {
        assert!(
            wait_until(&c.probe, timeout, |p| p
                .local
                .is_some_and(|pos| pos.mounted && pos.altitude > 3.))
            .await,
            "{:?}",
            c.probe.lock().unwrap()
        );
        c.input.lock().unwrap().climb = 0;
    }
    let (a, b) = (&flyers[0], &flyers[1]);
    b.input.lock().unwrap().pvp = true;
    assert!(wait_until(&b.probe, timeout, |p| p.denied).await);
    assert!(!b.probe.lock().unwrap().dealt);
    {
        let mut i = a.input.lock().unwrap();
        i.hostile = true;
        i.pvp = true;
    }
    assert!(wait_until(&a.probe, timeout, |p| p.dealt).await);
    a.input.lock().unwrap().pvp = false;
    assert!(wait_until(&b.probe, timeout, |p| p.dealt).await);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn independent_servers_route_tickets_and_share_character_ownership() {
    use toph_persistence::models::{AuditRecord, RealmRecord};
    let store = Store::connect(&SurrealConfig::memory()).await.unwrap();
    store.apply_schema().await.unwrap();
    store
        .create_realm(
            RealmRecord {
                server_id: "beta".into(),
                name: "Beta".into(),
                normalized_name: "beta".into(),
                region: "BR".into(),
            },
            AuditRecord {
                audit_id: 1,
                administrator_account_id: 1,
                action: "test".into(),
                target: "beta".into(),
                details: "test".into(),
                created_at: toph_game::persist::now_rfc3339(),
            },
        )
        .await
        .unwrap();
    seed_account(
        &store,
        900,
        "Islands",
        &[
            ("traveler", "Travel", "archer"),
            ("second", "Other", "warrior"),
        ],
    )
    .await;
    let node = |url: &str| {
        let mut cfg = test_config(SurrealConfig::memory());
        let c = Arc::make_mut(&mut cfg);
        c.routes =
            toph_protocol::play::RealmRoutes::parse("beta=https://beta.example", true).unwrap();
        c.primary_url = "https://main.example".into();
        c.worker_url = url.into();
        cfg
    };
    let primary = start_server(store.clone(), node("https://main.example")).await;
    let beta = start_server(store.clone(), node("https://beta.example")).await;
    let ticket = |realm| {
        issue_game_ticket(DEV_GAME_TICKET_KEY, 900, realm, 120)
            .unwrap()
            .0
    };
    let t = ticket("beta");
    let wrong = start_client(primary.boot.clone(), t.clone(), "traveler".into());
    assert!(
        wait_until(
            &wrong.probe,
            Duration::from_secs(12),
            |p| matches!(&p.auth,Some(AuthResult::Error{code}) if code=="server_unavailable")
                && p.local.is_none()
        )
        .await
    );
    let first = start_client(beta.boot.clone(), t, "traveler".into());
    assert!(wait_until(&first.probe, Duration::from_secs(12), |p| p.local.is_some()).await);
    let second = start_client(
        primary.boot.clone(),
        ticket("toph-alpha"),
        "traveler".into(),
    );
    assert!(
        wait_until(
            &second.probe,
            Duration::from_secs(12),
            |p| matches!(&p.auth,Some(AuthResult::Error{code}) if code=="already_playing")
                && p.local.is_none()
        )
        .await
    );
    let other = start_client(primary.boot.clone(), ticket("toph-alpha"), "second".into());
    assert!(
        wait_until(&other.probe, Duration::from_secs(12), |p| p.timeline_synced
            && p.players.len() == 1)
        .await
    );
    assert_eq!(first.probe.lock().unwrap().players.len(), 1);
}

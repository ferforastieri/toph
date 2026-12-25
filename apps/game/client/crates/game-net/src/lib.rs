use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::time::Duration;

use bevy::prelude::*;
use lightyear::prelude::client::input::InputSystems;
use lightyear::prelude::client::*;
use lightyear::prelude::input::native::{ActionState, InputMarker};
use lightyear::prelude::*;
use lightyear::websocket::client::WebSocketClientIo;
use lightyear::websocket::prelude::client::ClientConfig;
use toph_game_assets::Boot;
use toph_game_core::GameProtocolPlugin;
use toph_game_core::*;

#[derive(Resource, Default)]
struct AuthSent(bool);

#[derive(Resource, Default)]
struct PlaySeen(bool);

#[derive(Resource, Default)]
struct ConnectGate {
    frames: u32,
}

#[derive(Resource, Default)]
struct PendingActions {
    attack: bool,
    skill: bool,
    interact: bool,
    drink: bool,
}

pub struct GameNetPlugin;

impl Plugin for GameNetPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(ClientPlugins {
            tick_duration: Duration::from_secs_f64(1.0 / 60.0),
        });
        app.add_plugins(GameProtocolPlugin);
        app.insert_resource(PredictionManager::default());
        app.insert_resource(AuthSent(false));
        app.insert_resource(PlaySeen(false));
        app.insert_resource(PendingActions::default());
        app.insert_resource(ConnectGate::default());
        app.add_systems(Startup, configure_input_delay);
        app.add_systems(
            Update,
            (
                start_connection,
                latch_actions,
                mark_connected,
                receive_auth,
                receive_game_events,
                detect_disconnect,
                update_net_stats,
            )
                .chain(),
        );
        app.add_systems(
            FixedPreUpdate,
            buffer_input.in_set(InputSystems::WriteClientInputs),
        );
        app.add_systems(FixedUpdate, predict_movement);
        app.add_observer(handle_controlled_spawn);
    }
}

fn parse_ws_addr(url: &str) -> Option<SocketAddr> {
    let rest = url
        .strip_prefix("ws://")
        .or_else(|| url.strip_prefix("wss://"))?;
    let authority = rest.split('/').next()?;
    if let Ok(addr) = authority.parse::<SocketAddr>() {
        return Some(addr);
    }
    let host = authority.split(':').next()?;
    let port = if url.starts_with("wss://") { 443 } else { 80 };
    format!("{host}:{port}").parse().ok()
}

fn start_connection(mut commands: Commands, boot: Res<Boot>, mut gate: ResMut<ConnectGate>) {
    gate.frames = gate.frames.saturating_add(1);
    // Let the first rendered frames compile shaders before opening the socket, so
    // the initial ping/RTT sample is not polluted by startup stalls.
    if gate.frames != 4 {
        return;
    }
    let server_addr =
        parse_ws_addr(&boot.endpoint).unwrap_or_else(|| SocketAddr::from(([0, 0, 0, 0], 0)));
    let local_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), 0);
    let entity = commands
        .spawn((
            Client,
            RawClient,
            LocalAddr(local_addr),
            PeerAddr(server_addr),
            ReplicationSender,
            ReplicationReceiver,
            PingManager::new(PingConfig {
                ping_interval: Duration::from_millis(500),
            }),
            WebSocketClientIo::from_url(ws_client_config(), boot.endpoint.clone()),
        ))
        .id();
    commands.trigger(Connect { entity });
}

fn ws_client_config() -> ClientConfig {
    #[cfg(target_arch = "wasm32")]
    {
        ClientConfig
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        ClientConfig::builder().with_no_cert_validation()
    }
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

fn mark_connected(
    connected: Query<(), (With<Client>, Added<Connected>)>,
    mut senders: Query<&mut MessageSender<AuthRequest>, With<Client>>,
    boot: Res<Boot>,
    mut auth_sent: ResMut<AuthSent>,
    mut session: ResMut<SessionState>,
    mut stats: ResMut<NetStats>,
    play_seen: Res<PlaySeen>,
) {
    if connected.iter().next().is_none() {
        return;
    }
    stats.connected = true;
    stats.tick_hz = 60;
    if auth_sent.0 {
        return;
    }
    if let Ok(mut sender) = senders.single_mut() {
        sender.send::<GameChannel>(AuthRequest {
            ticket: boot.ticket.clone(),
            character_id: boot.character.id.clone(),
        });
        auth_sent.0 = true;
        if !play_seen.0 {
            session.phase = SessionPhase::Authenticating;
        }
    }
}

fn receive_auth(
    mut receivers: Query<&mut MessageReceiver<AuthResult>, With<Client>>,
    mut session: ResMut<SessionState>,
    mut play_seen: ResMut<PlaySeen>,
) {
    for mut receiver in &mut receivers {
        for message in receiver.receive() {
            match message {
                AuthResult::Ok(success) => {
                    session.auth = Some(success);
                    session.phase = SessionPhase::Playing;
                    play_seen.0 = true;
                    toph_game_assets::hide_page_overlay();
                }
                AuthResult::Error { code } => {
                    if !play_seen.0 {
                        session.phase = SessionPhase::Error(code);
                    }
                    toph_game_assets::hide_page_overlay();
                }
            }
        }
    }
}

fn receive_game_events(
    mut receivers: Query<&mut MessageReceiver<GameEvent>, With<Client>>,
    mut feed: ResMut<NoticeFeed>,
) {
    for mut receiver in &mut receivers {
        for event in receiver.receive() {
            match event {
                GameEvent::Notice { text, tone } => feed.push(text, tone),
            }
        }
    }
}

fn detect_disconnect(
    disconnected: Query<(), (With<Client>, With<Disconnected>)>,
    mut session: ResMut<SessionState>,
    mut stats: ResMut<NetStats>,
) {
    if disconnected.iter().next().is_none() {
        return;
    }
    stats.connected = false;
    if matches!(
        session.phase,
        SessionPhase::Playing | SessionPhase::Authenticating
    ) {
        session.phase = SessionPhase::Disconnected;
    }
}

fn update_net_stats(
    time: Res<Time<Real>>,
    pings: Query<&PingManager, With<Client>>,
    mut stats: ResMut<NetStats>,
    mut window: Local<(f32, u32)>,
) {
    let dt = time.delta_secs();
    if dt > 0.0 {
        window.0 += dt;
        window.1 += 1;
        if window.0 >= 0.5 {
            stats.fps = window.1 as f32 / window.0;
            window.0 = 0.0;
            window.1 = 0;
        }
    }
    if let Ok(ping) = pings.single() {
        stats.rtt_ms = ping.rtt().as_secs_f32() * 1000.0;
        stats.jitter_ms = ping.jitter().as_secs_f32() * 1000.0;
    }
}

fn latch_actions(
    keys: Res<ButtonInput<KeyCode>>,
    settings: Res<GameSettings>,
    mut touch: ResMut<GameTouchInput>,
    mut pending: ResMut<PendingActions>,
) {
    if settings.menu_open {
        touch.attack_pressed = false;
        touch.skill_pressed = false;
        touch.interact_pressed = false;
        touch.drink_pressed = false;
        return;
    }
    pending.attack |= keys.just_pressed(KeyCode::Space) || touch.attack_pressed;
    pending.skill |= keys.just_pressed(KeyCode::KeyF) || touch.skill_pressed;
    pending.interact |= keys.just_pressed(KeyCode::KeyE) || touch.interact_pressed;
    pending.drink |= keys.just_pressed(KeyCode::KeyR) || touch.drink_pressed;
    touch.attack_pressed = false;
    touch.skill_pressed = false;
    touch.interact_pressed = false;
    touch.drink_pressed = false;
}

#[allow(clippy::type_complexity)]
fn buffer_input(
    session: Res<SessionState>,
    orbit: Res<CameraOrbit>,
    settings: Res<GameSettings>,
    keys: Res<ButtonInput<KeyCode>>,
    touch: Res<GameTouchInput>,
    mut pending: ResMut<PendingActions>,
    mut query: Query<
        (&mut ActionState<PlayerInput>, Option<&PlayerVitals>),
        With<InputMarker<PlayerInput>>,
    >,
) {
    let w_down = keys.pressed(KeyCode::KeyW);
    let d_down = keys.pressed(KeyCode::KeyD);
    let Ok((mut action, vitals)) = query.single_mut() else {
        if w_down || d_down {
            info!(
                "diag buffer_input: no InputMarker entity (phase={:?})",
                session.phase
            );
        }
        return;
    };
    let attack = std::mem::take(&mut pending.attack);
    let skill = std::mem::take(&mut pending.skill);
    let interact = std::mem::take(&mut pending.interact);
    let drink = std::mem::take(&mut pending.drink);
    let touch_sprint = touch.sprint;

    if session.phase != SessionPhase::Playing
        || settings.menu_open
        || vitals.is_some_and(|vitals| !vitals.alive)
    {
        action.0 = PlayerInput::default();
        return;
    }

    let mut right = 0.0;
    let mut forward = 0.0;
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
        right += 1.0;
    }
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
        right -= 1.0;
    }
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
        forward += 1.0;
    }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
        forward -= 1.0;
    }
    if touch.move_x != 0.0 || touch.move_y != 0.0 {
        right = (right + touch.move_x).clamp(-1.0, 1.0);
        forward = (forward + touch.move_y).clamp(-1.0, 1.0);
    }
    let sprint =
        keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight) || touch_sprint;
    let (x, z) = quantize_world_input(right, forward, orbit.yaw);
    action.0 = PlayerInput {
        x,
        z,
        sprint,
        attack,
        skill,
        interact,
        drink,
    };
    if w_down || d_down {
        info!(
            "diag buffer_input: w={} d={} -> action={:?}",
            w_down, d_down, action.0
        );
    }
}

fn predict_movement(
    world: Res<GameWorldMap>,
    mut query: Query<(&mut Position, &ActionState<PlayerInput>, &PlayerVitals), With<Predicted>>,
) {
    for (mut position, input, vitals) in &mut query {
        if vitals.alive {
            apply_player_input(&world.0, &mut position, &input.0);
        }
    }
}

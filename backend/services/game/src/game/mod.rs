mod abilities;
mod diagnostics;
mod interest;
#[cfg(test)]
mod load;
mod pvp;
mod social;
mod town;
use interest::*;
mod transport;
use transport::*;
mod world;
use world::*;
mod connections;
use connections::*;
mod players;
use players::*;
mod progress;
use progress::*;
mod actions;
mod combat;
mod items;
use actions::*;
mod creatures;
use creatures::*;
mod saving;
use saving::*;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use bevy::prelude::*;
use lightyear::connection::client::Disconnect;
use lightyear::connection::server::Start;
use lightyear::prelude::input::native::ActionState;
use lightyear::prelude::server::*;
use lightyear::prelude::*;
use lightyear::webtransport::endpoint::WebTransportEndpoint;
use tokio::sync::mpsc as tokio_mpsc;
use toph_game_data::balance::Stats;
use toph_game_protocol::{
    AuthRequest, AuthResult, AuthSuccess, GameChannel, GameEvent, GameProtocolPlugin, NoticeTone,
};
use toph_persistence::Store;
use toph_persistence::models::Progress;
use toph_simulation::{
    ActionKind, LootInfo, MobHealth, MobInfo, MobKind, NodeInfo, NodeKind, NodeReady, PlayerAction,
    PlayerIdentity, PlayerInput, PlayerProgress, PlayerVitals, Position, TICK_HZ, WorldMap,
    apply_player_input,
};

use crate::auth::{AuthOutcome, LoadedCharacter, load_character};
use crate::config::GameConfig;
use crate::persist::{PersistPlayer, PersistSnapshot};

const PLAYER_ACTION_ANIMATION_TICKS: u64 = 22;
const PLAYER_RESPAWN_SECS: u64 = 5;
const MOB_RESPAWN_SECS: u64 = 12;
const MOB_ATTACK_INTERVAL_TICKS: u64 = 2 * TICK_HZ as u64;
const NODE_RESPAWN_SECS: u64 = 20;
const LOOT_EXPIRE_SECS: u64 = 90;
const LOOT_PICKUP_RANGE: f32 = 3.0;
const NODE_INTERACT_RANGE: f32 = 3.0;
const MOB_LEVEL: u32 = 1;
const MOB_MAX_HP: i32 = 90;
const MOB_ATTACK_RANGE: f32 = 28.0;
use toph_simulation::MAX_LEVEL;
const AUTH_TIMEOUT_TICKS: u64 = 10 * TICK_HZ as u64;
const REJECT_TIMEOUT_TICKS: u64 = 2 * TICK_HZ as u64;

#[derive(Resource, Clone)]
pub struct ServerResources {
    pub config: Arc<GameConfig>,
    pub world: Arc<WorldMap>,
    pub store: Store,
    pub runtime: tokio::runtime::Handle,
    pub persistence: tokio_mpsc::Sender<PersistSnapshot>,
    pub auth_tx: tokio_mpsc::UnboundedSender<AuthOutcome>,
}

#[derive(Resource)]
pub struct AuthInbox(pub Mutex<tokio_mpsc::UnboundedReceiver<AuthOutcome>>);

#[derive(Component)]
struct LinkSession {
    connected_tick: u64,
    auth_read: AuthRead,
    authenticated: bool,
    rejected_tick: Option<u64>,
}

#[derive(Component)]
struct PlayerSession {
    lease: String,
    leased_at: std::time::Instant,
    peer_id: PeerId,
    client: Entity,
    realm: String,
    character_id: String,
    base_stats: Stats,
    clan: String,
    charm: bool,
    next_request: u64,
    next_attack_tick: u64,
    skill: toph_game_data::skills::Skill,
    next_skill: u64,
    guard: (u64, i64),
    inspired: (u64, i64),
    recover_tick: u64,
    next_regen_tick: u64,
    action_until_tick: u64,
    action_seq: u32,
}

#[derive(Component)]
struct MobRuntime {
    index: u32,
    next_hit_tick: u64,
    respawn_tick: u64,
    target: Option<Entity>,
}

#[derive(Component)]
struct NodeRuntime {
    respawn_tick: u64,
}

#[derive(Component)]
struct LootRuntime {
    owner: String,
    expires_tick: u64,
}

pub struct ServerGamePlugin;

impl Plugin for ServerGamePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(RoomPlugin)
            .init_resource::<Regions>()
            .init_resource::<Saves>()
            .init_resource::<town::Orders>()
            .init_resource::<social::Parties>()
            .init_resource::<diagnostics::TickWindow>()
            .add_systems(FixedFirst, diagnostics::begin_tick)
            .add_systems(FixedLast, diagnostics::finish_tick)
            .add_systems(Startup, start_server)
            .add_systems(
                FixedUpdate,
                (
                    enforce_leases,
                    move_players,
                    update_interest,
                    pvp::track,
                    abilities::support,
                    pvp::resolve,
                    attack,
                    items::use_items,
                    tick_mobs,
                    tick_timers,
                    send_private_progress,
                    persist_players,
                )
                    .chain(),
            )
            .add_systems(
                Update,
                (
                    update_readiness,
                    handle_new_links,
                    receive_auth_requests,
                    process_auth_outcomes,
                    // Lightyear clears message receivers in Last, even on
                    // frames where the fixed simulation did not run.
                    town::process,
                    cleanup_disconnected_players,
                    enforce_link_timeouts,
                )
                    .chain(),
            );
    }
}

/// Builds the headless Bevy + Lightyear server app. The caller owns the Tokio
/// runtime, SurrealDB store and persistence worker.
pub fn build_app(
    config: Arc<GameConfig>,
    store: Store,
    persistence: tokio_mpsc::Sender<PersistSnapshot>,
    runtime: tokio::runtime::Handle,
) -> Result<App, String> {
    let world = WorldMap::load(&config.world_id)
        .ok_or_else(|| format!("unknown world: {}", config.world_id))?;
    let (auth_tx, auth_rx) = tokio_mpsc::unbounded_channel();
    let mut app = App::new();
    app.add_plugins(
        MinimalPlugins.set(bevy::app::ScheduleRunnerPlugin::run_loop(
            Duration::from_secs_f64(1.0 / 120.0),
        )),
    );
    app.add_plugins(bevy::input::InputPlugin);
    app.add_plugins(bevy::state::app::StatesPlugin);
    app.add_plugins(ServerPlugins {
        tick_duration: Duration::from_secs_f64(1.0 / f64::from(config.tick_rate_hz)),
    });
    app.add_plugins(GameProtocolPlugin);
    app.insert_resource(ServerResources {
        config,
        world: Arc::new(world),
        store,
        runtime,
        persistence,
        auth_tx,
    });
    app.insert_resource(AuthInbox(Mutex::new(auth_rx)));
    app.add_plugins(ServerGamePlugin);
    Ok(app)
}

fn now_tick(timeline: &LocalTimeline) -> u64 {
    u64::from(timeline.tick().0)
}

fn roll(chance: i64) -> bool {
    (uuid::Uuid::new_v4().as_u128() % 100) < chance.clamp(0, 100) as u128
}

fn notify(
    senders: &mut Query<&mut MessageSender<GameEvent>, With<ClientOf>>,
    client: Entity,
    text: impl Into<String>,
    tone: NoticeTone,
) {
    if let Ok(mut sender) = senders.get_mut(client) {
        sender.send::<GameChannel>(GameEvent::Notice {
            text: text.into(),
            tone,
        });
    }
}

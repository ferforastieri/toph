use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use bevy::prelude::*;
use lightyear::connection::client::Disconnect;
use lightyear::connection::server::Start;
use lightyear::prelude::input::native::ActionState;
use lightyear::prelude::server::*;
use lightyear::prelude::*;
use lightyear::websocket::endpoint::{ServerConfig, WebSocketEndpoint};
use tokio::sync::mpsc as tokio_mpsc;
use toph_game_protocol::{GameChannel, GameProtocolPlugin};
use toph_persistence::Store;
use toph_persistence::models::Progress;
use toph_protocol::balance::Stats;
use toph_simulation::{
    ActionKind, AuthRequest, AuthResult, AuthSuccess, GameEvent, LootInfo, MobHealth, MobInfo,
    MobKind, NodeInfo, NodeKind, NodeReady, NoticeTone, PlayerAction, PlayerIdentity, PlayerInput,
    PlayerVitals, Position, TICK_HZ, WorldMap, apply_player_input,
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
const MAX_LEVEL: i32 = 110;
const AUTH_TIMEOUT_TICKS: u64 = 10 * TICK_HZ as u64;
const REJECT_TIMEOUT_TICKS: u64 = 2 * TICK_HZ as u64;

#[derive(Resource, Clone)]
pub struct ServerResources {
    pub config: Arc<GameConfig>,
    pub world: Arc<WorldMap>,
    pub store: Store,
    pub runtime: tokio::runtime::Handle,
    pub persistence: tokio_mpsc::UnboundedSender<PersistSnapshot>,
    pub auth_tx: tokio_mpsc::UnboundedSender<AuthOutcome>,
}

#[derive(Resource)]
pub struct AuthInbox(pub Mutex<tokio_mpsc::UnboundedReceiver<AuthOutcome>>);

#[derive(Component)]
struct LinkSession {
    connected_tick: u64,
    auth_pending: bool,
    authenticated: bool,
    rejected_tick: Option<u64>,
}

#[derive(Component)]
struct PlayerSession {
    client: Entity,
    realm: String,
    character_id: String,
    base_stats: Stats,
    next_attack_tick: u64,
    recover_tick: u64,
    next_regen_tick: u64,
    action_until_tick: u64,
    action_seq: u32,
    last_saved: Option<Progress>,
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
    expires_tick: u64,
}

pub struct ServerGamePlugin;

impl Plugin for ServerGamePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (start_server, spawn_world).chain())
            .add_systems(
                FixedUpdate,
                (
                    move_players,
                    player_actions,
                    tick_mobs,
                    tick_timers,
                    persist_players,
                )
                    .chain(),
            )
            .add_systems(
                Update,
                (
                    handle_new_links,
                    receive_auth_requests,
                    process_auth_outcomes,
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
    persistence: tokio_mpsc::UnboundedSender<PersistSnapshot>,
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

fn start_server(mut commands: Commands, resources: Res<ServerResources>) {
    let ws_addr = resources
        .config
        .ws_bind_addr
        .parse::<std::net::SocketAddr>()
        .expect("validated ws bind address");
    let config = ServerConfig::builder()
        .with_bind_address(ws_addr)
        .with_no_encryption();
    let server = commands
        .spawn((RawServer, LocalAddr(ws_addr), WebSocketEndpoint { config }))
        .id();
    commands.trigger(Start { entity: server });
    tracing::info!(
        http = %resources.config.bind_addr,
        ws = %resources.config.ws_bind_addr,
        tick_hz = resources.config.tick_rate_hz,
        world = %resources.world.id,
        "toph-game server starting"
    );
}

fn spawn_world(mut commands: Commands, resources: Res<ServerResources>) {
    for (index, mob) in resources.world.mobs.iter().enumerate() {
        commands.spawn((
            Position::new(mob.x, mob.z),
            MobInfo {
                kind: MobKind::Sombra,
                level: MOB_LEVEL,
            },
            MobHealth {
                hp: MOB_MAX_HP,
                max_hp: MOB_MAX_HP,
                alive: true,
            },
            MobRuntime {
                index: index as u32,
                next_hit_tick: 0,
                respawn_tick: 0,
                target: None,
            },
            Replicate::to_clients(NetworkTarget::All),
        ));
    }
    for (index, node) in resources.world.nodes.iter().enumerate() {
        let kind = if node.kind == "cristal" {
            NodeKind::Crystal
        } else {
            NodeKind::Herb
        };
        commands.spawn((
            Position::new(node.x, node.z),
            NodeInfo {
                index: index as u32,
                kind,
            },
            NodeReady(true),
            NodeRuntime { respawn_tick: 0 },
            Replicate::to_clients(NetworkTarget::All),
        ));
    }
}

fn now_tick(timeline: &LocalTimeline) -> u64 {
    u64::from(timeline.tick().0)
}

fn handle_new_links(
    mut commands: Commands,
    timeline: Res<LocalTimeline>,
    links: Query<Entity, (With<ClientOf>, Added<Connected>)>,
) {
    let tick = now_tick(&timeline);
    for entity in &links {
        commands.entity(entity).insert((
            ReplicationSender,
            LinkSession {
                connected_tick: tick,
                auth_pending: false,
                authenticated: false,
                rejected_tick: None,
            },
        ));
    }
}

fn receive_auth_requests(
    resources: Res<ServerResources>,
    mut links: Query<(Entity, &mut MessageReceiver<AuthRequest>, &mut LinkSession), With<ClientOf>>,
) {
    for (client, mut receiver, mut link) in &mut links {
        for request in receiver.receive() {
            if link.authenticated || link.auth_pending || link.rejected_tick.is_some() {
                continue;
            }
            link.auth_pending = true;
            let store = resources.store.clone();
            let config = resources.config.clone();
            let world = resources.world.clone();
            let auth_tx = resources.auth_tx.clone();
            resources.runtime.spawn(async move {
                let result = load_character(&store, &config, &world, &request).await;
                let _ = auth_tx.send(AuthOutcome { client, result });
            });
            break;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn process_auth_outcomes(
    mut commands: Commands,
    resources: Res<ServerResources>,
    inbox: Res<AuthInbox>,
    timeline: Res<LocalTimeline>,
    mut senders: Query<&mut MessageSender<AuthResult>, With<ClientOf>>,
    mut links: Query<(&mut LinkSession, &RemoteId), With<ClientOf>>,
    players: Query<&PlayerSession>,
) {
    let outcomes: Vec<AuthOutcome> = {
        let mut rx = inbox.0.lock().expect("auth inbox lock");
        let mut outcomes = Vec::new();
        while let Ok(outcome) = rx.try_recv() {
            outcomes.push(outcome);
        }
        outcomes
    };
    let tick = now_tick(&timeline);
    for outcome in outcomes {
        let Ok((mut link, remote_id)) = links.get_mut(outcome.client) else {
            continue;
        };
        link.auth_pending = false;
        match outcome.result {
            Err(code) => {
                if let Ok(mut sender) = senders.get_mut(outcome.client) {
                    sender.send::<GameChannel>(AuthResult::Error { code });
                }
                link.rejected_tick = Some(tick);
            }
            Ok(loaded) => {
                if players
                    .iter()
                    .any(|session| session.character_id == loaded.character_id)
                {
                    if let Ok(mut sender) = senders.get_mut(outcome.client) {
                        sender.send::<GameChannel>(AuthResult::Error {
                            code: "already_playing".into(),
                        });
                    }
                    link.rejected_tick = Some(tick);
                    continue;
                }
                let success = spawn_player(
                    &mut commands,
                    &resources,
                    &loaded,
                    outcome.client,
                    remote_id.0,
                    tick,
                );
                link.authenticated = true;
                if let Ok(mut sender) = senders.get_mut(outcome.client) {
                    sender.send::<GameChannel>(AuthResult::Ok(success));
                }
            }
        }
    }
}

fn spawn_player(
    commands: &mut Commands,
    resources: &ServerResources,
    loaded: &LoadedCharacter,
    client: Entity,
    peer_id: PeerId,
    tick: u64,
) -> AuthSuccess {
    let hz = u64::from(resources.config.tick_rate_hz.max(1));
    let stats = loaded.stats.at_level(loaded.progress.level);
    let max_hp = stats.max_hp.clamp(1, i64::from(i32::MAX)) as i32;
    let max_mana = stats.max_mana.clamp(1, i64::from(i32::MAX)) as i32;
    let hp = ((loaded.progress.hp_percent * i64::from(max_hp)) / 100)
        .clamp(i64::from(loaded.progress.hp_percent > 0), i64::from(max_hp)) as i32;
    let mana = ((loaded.progress.mana_percent * i64::from(max_mana)) / 100)
        .clamp(0, i64::from(max_mana)) as i32;
    let alive = hp > 0;
    let level = loaded.progress.level.clamp(1, i64::from(MAX_LEVEL)) as i32;
    let xp = loaded.progress.xp;
    let xp_next = if level >= MAX_LEVEL {
        0
    } else {
        100 * i64::from(level)
    };
    let vitals = PlayerVitals {
        level,
        hp,
        max_hp,
        mana,
        max_mana,
        xp,
        xp_next,
        crystals: loaded.progress.crystals,
        potions: loaded.progress.potions,
        alive,
    };
    let progress = progress_from(&vitals);
    let action = PlayerAction::default();
    let session = PlayerSession {
        client,
        realm: loaded.realm.clone(),
        character_id: loaded.character_id.clone(),
        base_stats: loaded.stats,
        next_attack_tick: 0,
        recover_tick: if alive {
            0
        } else {
            tick + PLAYER_RESPAWN_SECS * hz
        },
        next_regen_tick: tick + hz,
        action_until_tick: 0,
        action_seq: 0,
        last_saved: Some(progress),
    };
    commands.spawn((
        loaded.position,
        PlayerIdentity {
            character_id: loaded.character_id.clone(),
            name: loaded.name.clone(),
            archetype: loaded.archetype.clone(),
        },
        vitals.clone(),
        action,
        session,
        Replicate::to_clients(NetworkTarget::All),
        PredictionTarget::to_clients(NetworkTarget::Single(peer_id)),
        InterpolationTarget::to_clients(NetworkTarget::AllExceptSingle(peer_id)),
        ControlledBy {
            owner: client,
            lifetime: Default::default(),
        },
    ));
    AuthSuccess {
        character_id: loaded.character_id.clone(),
        name: loaded.name.clone(),
        archetype: loaded.archetype.clone(),
        world_id: resources.world.id.clone(),
        world_name: resources.world.name.clone(),
        server_time_tick: tick,
        tick_rate_hz: resources.config.tick_rate_hz,
        position: loaded.position,
        level,
        hp,
        max_hp,
        mana,
        max_mana,
        xp,
        xp_next,
        crystals: loaded.progress.crystals,
        potions: loaded.progress.potions,
    }
}

fn cleanup_disconnected_players(
    mut commands: Commands,
    resources: Res<ServerResources>,
    timeline: Res<LocalTimeline>,
    players: Query<(Entity, &PlayerSession, &PlayerVitals, &Position)>,
    links: Query<(), (With<ClientOf>, With<Connected>)>,
    mut mobs: Query<&mut MobRuntime, With<MobHealth>>,
) {
    let tick = now_tick(&timeline);
    for (entity, session, vitals, position) in &players {
        if links.contains(session.client) {
            continue;
        }
        let progress = progress_from(vitals);
        let mut changes = HashMap::new();
        if session.last_saved.as_ref() != Some(&progress) {
            changes.insert(session.character_id.clone(), progress);
        }
        let _ = resources.persistence.send(PersistSnapshot {
            changes,
            confirmed: None,
            realm: session.realm.clone(),
            world_id: resources.config.world_id.clone(),
            tick,
            players: vec![PersistPlayer {
                character_id: session.character_id.clone(),
                x: position.x,
                z: position.z,
            }],
        });
        for mut mob in &mut mobs {
            if mob.target == Some(entity) {
                mob.target = None;
            }
        }
        commands.entity(entity).despawn();
    }
}

fn enforce_link_timeouts(
    mut commands: Commands,
    timeline: Res<LocalTimeline>,
    links: Query<(Entity, &LinkSession), With<ClientOf>>,
) {
    let tick = now_tick(&timeline);
    for (entity, link) in &links {
        let timed_out = (!link.authenticated
            && tick.saturating_sub(link.connected_tick) > AUTH_TIMEOUT_TICKS)
            || link
                .rejected_tick
                .is_some_and(|rejected| tick.saturating_sub(rejected) > REJECT_TIMEOUT_TICKS);
        if timed_out {
            commands.trigger(Disconnect { entity });
        }
    }
}

fn move_players(
    resources: Res<ServerResources>,
    mut players: Query<(&mut Position, &ActionState<PlayerInput>, &PlayerVitals)>,
) {
    for (mut position, input, vitals) in &mut players {
        if !vitals.alive {
            continue;
        }
        apply_player_input(&resources.world, &mut position, &input.0);
    }
}

fn roll(chance: i64) -> bool {
    (uuid::Uuid::new_v4().as_u128() % 100) < chance.clamp(0, 100) as u128
}

fn progress_from(vitals: &PlayerVitals) -> Progress {
    let max_hp = i64::from(vitals.max_hp.max(1));
    let max_mana = i64::from(vitals.max_mana.max(1));
    Progress {
        level: i64::from(vitals.level),
        hp_percent: if vitals.hp <= 0 {
            0
        } else {
            ((i64::from(vitals.hp) * 100 + max_hp - 1) / max_hp).clamp(0, 100)
        },
        mana_percent: if vitals.max_mana <= 0 {
            0
        } else {
            ((i64::from(vitals.mana) * 100 + max_mana - 1) / max_mana).clamp(0, 100)
        },
        xp: vitals.xp,
        crystals: vitals.crystals,
        potions: vitals.potions,
    }
}

fn set_action(action: &mut PlayerAction, session: &mut PlayerSession, kind: ActionKind, tick: u64) {
    action.kind = kind;
    session.action_seq = session.action_seq.wrapping_add(1);
    action.seq = session.action_seq;
    session.action_until_tick = tick + PLAYER_ACTION_ANIMATION_TICKS;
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

fn add_rewards(
    vitals: &mut PlayerVitals,
    base_stats: Stats,
    xp: i64,
    crystals: i64,
    potions: i64,
) -> Option<i32> {
    vitals.crystals += crystals;
    vitals.potions += potions;
    vitals.xp += xp;
    let mut leveled = None;
    while vitals.level < MAX_LEVEL && vitals.xp >= 100 * i64::from(vitals.level) {
        vitals.xp -= 100 * i64::from(vitals.level);
        vitals.level += 1;
        leveled = Some(vitals.level);
    }
    if vitals.level >= MAX_LEVEL {
        vitals.xp = 0;
    }
    if let Some(level) = leveled {
        let stats = base_stats.at_level(i64::from(level));
        let new_max_hp = stats.max_hp.clamp(1, i64::from(i32::MAX)) as i32;
        let new_max_mana = stats.max_mana.clamp(1, i64::from(i32::MAX)) as i32;
        let hp_gain = (new_max_hp - vitals.max_hp).max(0);
        let mana_gain = (new_max_mana - vitals.max_mana).max(0);
        vitals.max_hp = new_max_hp;
        vitals.max_mana = new_max_mana;
        vitals.hp = (vitals.hp + hp_gain).min(new_max_hp);
        vitals.mana = (vitals.mana + mana_gain).min(new_max_mana);
        vitals.xp_next = 100 * i64::from(level);
    } else {
        vitals.xp_next = if vitals.level >= MAX_LEVEL {
            0
        } else {
            100 * i64::from(vitals.level)
        };
    }
    leveled
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn player_actions(
    mut commands: Commands,
    timeline: Res<LocalTimeline>,
    mut players: Query<
        (
            Entity,
            &Position,
            &mut PlayerVitals,
            &mut PlayerAction,
            &mut PlayerSession,
            &ActionState<PlayerInput>,
        ),
        Without<MobHealth>,
    >,
    mut mobs: Query<
        (Entity, &Position, &mut MobHealth, &mut MobRuntime, &MobInfo),
        Without<PlayerSession>,
    >,
    mut nodes: Query<(&Position, &mut NodeReady, &mut NodeRuntime, &NodeInfo)>,
    loot: Query<(Entity, &Position, &LootInfo)>,
    mut senders: Query<&mut MessageSender<GameEvent>, With<ClientOf>>,
) {
    let tick = now_tick(&timeline);
    let hz = TICK_HZ as u64;
    for (player_entity, position, mut vitals, mut action, mut session, inputs) in &mut players {
        if !vitals.alive {
            continue;
        }
        let input = &inputs.0;
        let stats = session.base_stats.at_level(i64::from(vitals.level));
        let client = session.client;

        if input.attack || input.skill {
            if tick < session.next_attack_tick {
                continue;
            }
            let skill = input.skill;
            if skill && i64::from(vitals.mana) < stats.mana_cost {
                notify(&mut senders, client, "Mana insuficiente", NoticeTone::Error);
                continue;
            }
            let mut best: Option<(Entity, f32)> = None;
            for (mob_entity, mob_position, mob_health, _, _) in &mobs {
                if !mob_health.alive {
                    continue;
                }
                let distance = position.distance(*mob_position);
                if distance <= stats.range as f32
                    && best.is_none_or(|(_, best_distance)| distance < best_distance)
                {
                    best = Some((mob_entity, distance));
                }
            }
            let Some((mob_entity, _)) = best else {
                notify(&mut senders, client, "Sem alvo por perto", NoticeTone::Info);
                continue;
            };
            let Ok((_, mob_position, mut mob_health, mut runtime, mob_info)) =
                mobs.get_mut(mob_entity)
            else {
                continue;
            };
            if skill {
                vitals.mana = (vitals.mana - stats.mana_cost as i32).max(0);
            }
            let interval = (stats.interval_ms.max(1) as u64 * hz).div_ceil(1000).max(1);
            session.next_attack_tick = tick + interval;
            set_action(
                &mut action,
                &mut session,
                if skill {
                    ActionKind::Skill
                } else {
                    ActionKind::Attack
                },
                tick,
            );
            if runtime.target.is_none() {
                runtime.next_hit_tick = tick + hz;
            }
            runtime.target = Some(player_entity);
            if !roll(stats.accuracy - 5) {
                notify(&mut senders, client, "Errou", NoticeTone::Combat);
                continue;
            }
            let critical = roll(stats.crit);
            let power = if skill {
                stats.magic_attack
            } else {
                stats.physical_attack
            };
            let bonus = 100
                + stats.damage_boost
                + stats.monster_boost
                + if skill { stats.skill_boost } else { 0 };
            let multiplier = if critical {
                100 + stats.crit_damage
            } else {
                100
            };
            let damage = (power * bonus * multiplier / 10000).max(1) as i32;
            mob_health.hp = (mob_health.hp - damage).max(0);
            notify(
                &mut senders,
                client,
                format!("{}{}", if critical { "✦ " } else { "" }, damage),
                NoticeTone::Combat,
            );
            if mob_health.hp == 0 {
                mob_health.alive = false;
                runtime.respawn_tick = tick + MOB_RESPAWN_SECS * hz;
                runtime.target = None;
                let xp = 25 * (100 + stats.xp_boost) / 100;
                let crystals = 1 + i64::from(roll(stats.extra_drop));
                let potions = i64::from(mob_info.kind == MobKind::Sombra && runtime.index % 2 == 1);
                commands.spawn((
                    Position::new(mob_position.x, mob_position.z),
                    LootInfo {
                        xp,
                        crystals,
                        potions,
                    },
                    LootRuntime {
                        expires_tick: tick + LOOT_EXPIRE_SECS * hz,
                    },
                    Replicate::to_clients(NetworkTarget::All),
                ));
            }
            continue;
        }

        if input.interact {
            let mut nearest_loot = None;
            let mut best_distance = f32::MAX;
            for (loot_entity, loot_position, _) in &loot {
                let distance = position.distance(*loot_position);
                if distance <= LOOT_PICKUP_RANGE && distance < best_distance {
                    best_distance = distance;
                    nearest_loot = Some((loot_entity, *loot_position));
                }
            }
            if let Some((loot_entity, _)) = nearest_loot {
                let Ok((_, _, info)) = loot.get(loot_entity) else {
                    continue;
                };
                let info = *info;
                commands.entity(loot_entity).despawn();
                set_action(&mut action, &mut session, ActionKind::Collect, tick);
                if let Some(level) = add_rewards(
                    &mut vitals,
                    session.base_stats,
                    info.xp,
                    info.crystals,
                    info.potions,
                ) {
                    notify(
                        &mut senders,
                        client,
                        format!("Nível {level}!"),
                        NoticeTone::Loot,
                    );
                }
                notify(
                    &mut senders,
                    client,
                    format!(
                        "+{} XP, +{} cristais, +{} poções",
                        info.xp, info.crystals, info.potions
                    ),
                    NoticeTone::Loot,
                );
                continue;
            }
            let mut harvested = None;
            for (node_position, mut ready, mut runtime, info) in &mut nodes {
                if ready.0 && position.distance(*node_position) <= NODE_INTERACT_RANGE {
                    ready.0 = false;
                    runtime.respawn_tick = tick + NODE_RESPAWN_SECS * hz;
                    harvested = Some(info.clone());
                    break;
                }
            }
            if let Some(info) = harvested {
                let (xp, crystals, potions, label) = match info.kind {
                    NodeKind::Crystal => (15, 2, 0, "2 cristais"),
                    NodeKind::Herb => (10, 0, 1, "1 poção"),
                };
                set_action(&mut action, &mut session, ActionKind::Collect, tick);
                if let Some(level) =
                    add_rewards(&mut vitals, session.base_stats, xp, crystals, potions)
                {
                    notify(
                        &mut senders,
                        client,
                        format!("Nível {level}!"),
                        NoticeTone::Loot,
                    );
                }
                notify(
                    &mut senders,
                    client,
                    format!("Coletou {label} (+{xp} XP)"),
                    NoticeTone::Loot,
                );
            }
            continue;
        }

        if input.drink && vitals.potions > 0 && vitals.hp < vitals.max_hp {
            vitals.potions -= 1;
            vitals.hp = (vitals.hp + (vitals.max_hp / 3).max(1)).min(vitals.max_hp);
            set_action(&mut action, &mut session, ActionKind::Drink, tick);
            notify(&mut senders, client, "Poção usada", NoticeTone::Loot);
        }
    }
}

#[allow(clippy::type_complexity)]
fn tick_mobs(
    timeline: Res<LocalTimeline>,
    mut mobs: Query<(&Position, &mut MobHealth, &mut MobRuntime, &MobInfo), Without<PlayerSession>>,
    mut players: Query<
        (
            &Position,
            &mut PlayerVitals,
            &mut PlayerAction,
            &mut PlayerSession,
        ),
        Without<MobInfo>,
    >,
    mut senders: Query<&mut MessageSender<GameEvent>, With<ClientOf>>,
) {
    let tick = now_tick(&timeline);
    let hz = TICK_HZ as u64;
    for (mob_position, mob_health, mut runtime, mob_info) in &mut mobs {
        if !mob_health.alive {
            continue;
        }
        let Some(target) = runtime.target else {
            continue;
        };
        let Ok((player_position, mut vitals, mut action, mut session)) = players.get_mut(target)
        else {
            runtime.target = None;
            continue;
        };
        if !vitals.alive || player_position.distance(*mob_position) > MOB_ATTACK_RANGE {
            runtime.target = None;
            continue;
        }
        if tick < runtime.next_hit_tick {
            continue;
        }
        runtime.next_hit_tick = tick + MOB_ATTACK_INTERVAL_TICKS;
        let stats = session.base_stats.at_level(i64::from(vitals.level));
        if roll(stats.evasion) {
            notify(&mut senders, session.client, "Esquiva", NoticeTone::Combat);
            continue;
        }
        let mut damage = 24 + i64::from(mob_info.level) * 4;
        if roll(15 - stats.crit_evasion) {
            damage = damage * (150 - stats.crit_reduction).max(100) / 100;
        }
        damage = damage * 100 / (100 + stats.physical_defense);
        damage = damage * (100 - stats.monster_reduction) * (100 - stats.damage_reduction) / 10000;
        let damage = damage.max(1) as i32;
        vitals.hp = (vitals.hp - damage).max(0);
        if vitals.hp == 0 {
            vitals.alive = false;
            session.recover_tick = tick + PLAYER_RESPAWN_SECS * hz;
            runtime.target = None;
            set_action(&mut action, &mut session, ActionKind::Die, tick);
            notify(&mut senders, session.client, "Você caiu", NoticeTone::Error);
        } else {
            set_action(&mut action, &mut session, ActionKind::Hit, tick);
            notify(
                &mut senders,
                session.client,
                format!("-{damage}"),
                NoticeTone::Combat,
            );
        }
    }
}

fn tick_timers(
    mut commands: Commands,
    timeline: Res<LocalTimeline>,
    mut players: Query<(&mut PlayerVitals, &mut PlayerAction, &mut PlayerSession)>,
    mut mobs: Query<(&mut MobHealth, &mut MobRuntime), Without<PlayerSession>>,
    mut nodes: Query<(&mut NodeReady, &mut NodeRuntime)>,
    loot: Query<(Entity, &LootRuntime)>,
    mut senders: Query<&mut MessageSender<GameEvent>, With<ClientOf>>,
) {
    let tick = now_tick(&timeline);
    let hz = TICK_HZ as u64;
    for (mut vitals, mut action, mut session) in &mut players {
        if action.kind != ActionKind::None && tick >= session.action_until_tick {
            action.kind = ActionKind::None;
        }
        if !vitals.alive {
            if tick >= session.recover_tick {
                vitals.hp = vitals.max_hp;
                vitals.mana = vitals.max_mana;
                vitals.alive = true;
                session.next_regen_tick = tick + hz;
                notify(
                    &mut senders,
                    session.client,
                    "Você está de pé",
                    NoticeTone::Info,
                );
            }
            continue;
        }
        if tick >= session.next_regen_tick {
            session.next_regen_tick = tick + hz;
            let stats = session.base_stats.at_level(i64::from(vitals.level));
            vitals.mana = (vitals.mana + stats.mana_regen as i32).min(vitals.max_mana);
            vitals.hp = (vitals.hp + stats.hp_regen as i32).min(vitals.max_hp);
        }
    }
    for (mut health, mut runtime) in &mut mobs {
        if !health.alive && tick >= runtime.respawn_tick {
            health.hp = health.max_hp;
            health.alive = true;
            runtime.target = None;
            runtime.next_hit_tick = 0;
        }
    }
    for (mut ready, runtime) in &mut nodes {
        if !ready.0 && tick >= runtime.respawn_tick {
            ready.0 = true;
        }
    }
    for (entity, runtime) in &loot {
        if tick >= runtime.expires_tick {
            commands.entity(entity).despawn();
        }
    }
}

fn persist_players(
    resources: Res<ServerResources>,
    timeline: Res<LocalTimeline>,
    mut players: Query<(&PlayerVitals, &Position, &mut PlayerSession)>,
) {
    let tick = now_tick(&timeline);
    let every = resources.config.persist_every_ticks.max(1);
    if !tick.is_multiple_of(every) {
        return;
    }
    let mut changes = HashMap::new();
    let mut by_realm: HashMap<String, Vec<PersistPlayer>> = HashMap::new();
    for (vitals, position, mut session) in &mut players {
        let progress = progress_from(vitals);
        if session.last_saved.as_ref() != Some(&progress) {
            session.last_saved = Some(progress.clone());
            changes.insert(session.character_id.clone(), progress);
        }
        by_realm
            .entry(session.realm.clone())
            .or_default()
            .push(PersistPlayer {
                character_id: session.character_id.clone(),
                x: position.x,
                z: position.z,
            });
    }
    if !changes.is_empty() {
        let _ = resources.persistence.send(PersistSnapshot {
            changes,
            confirmed: None,
            realm: String::new(),
            world_id: resources.config.world_id.clone(),
            tick,
            players: Vec::new(),
        });
    }
    for (realm, players) in by_realm {
        let _ = resources.persistence.send(PersistSnapshot {
            changes: HashMap::new(),
            confirmed: None,
            realm,
            world_id: resources.config.world_id.clone(),
            tick,
            players,
        });
    }
}

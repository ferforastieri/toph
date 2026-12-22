use std::collections::HashMap;
use std::sync::mpsc::{self as std_mpsc, Sender};
use std::thread;
use std::time::{Duration, Instant};

use tokio::sync::{broadcast, mpsc as tokio_mpsc, oneshot};
use toph_protocol::PlayerSnapshot;
use toph_simulation::{Position, Simulation, WorldBounds};

use crate::combat::{Action, Combat};
use crate::config::GameConfig;
use toph_persistence::models::Progress;
use toph_protocol::{CombatView, balance::Stats};

#[derive(Debug, Clone)]
pub struct SimEvent {
    pub combat: Box<CombatView>,
    pub session_id: String,
    pub tick: u64,
    pub players: Vec<PlayerSnapshot>,
}

#[derive(Debug, Clone)]
pub struct PersistPlayer {
    pub character_id: String,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug)]
pub struct PersistSnapshot {
    pub changes: HashMap<String, Progress>,
    pub confirmed: Option<oneshot::Sender<Vec<String>>>,
    pub realm: String,
    pub world_id: String,
    pub tick: u64,
    pub players: Vec<PersistPlayer>,
}

// Keep the newest state per character while the database worker is busy.
// A reconnect can race both an outstanding write and a stale database read.
const LOAD_WINDOW: Duration = Duration::from_secs(30);
#[derive(Default)]
struct ProgressBuffer {
    latest: HashMap<String, Progress>,
    disconnected: HashMap<String, Instant>,
    dirty: std::collections::HashSet<String>,
    writing: Option<oneshot::Receiver<Vec<String>>>,
}

impl ProgressBuffer {
    fn flush(
        &mut self,
        tx: &tokio_mpsc::UnboundedSender<PersistSnapshot>,
        tick: u64,
        world_id: &str,
    ) {
        if let Some(rx) = &mut self.writing {
            match rx.try_recv() {
                Ok(failed) => self.dirty.extend(failed),
                Err(oneshot::error::TryRecvError::Empty) => return,
                Err(oneshot::error::TryRecvError::Closed) => {
                    self.dirty.extend(self.latest.keys().cloned())
                }
            }
            self.writing = None;
        }
        self.disconnected.retain(|id, time| {
            if time.elapsed() <= LOAD_WINDOW || self.dirty.contains(id) {
                return true;
            }
            self.latest.remove(id);
            false
        });
        if self.dirty.is_empty() {
            return;
        }
        let (confirmed, rx) = oneshot::channel();
        let changes = self
            .dirty
            .iter()
            .map(|id| (id.clone(), self.latest[id].clone()))
            .collect();
        if tx
            .send(PersistSnapshot {
                world_id: world_id.into(),
                realm: String::new(),
                tick,
                players: vec![],
                changes,
                confirmed: Some(confirmed),
            })
            .is_ok()
        {
            self.dirty.clear();
            self.writing = Some(rx);
        }
    }
}

enum SimCommand {
    Act(String, Action),
    Profiles(HashMap<String, Stats>),
    Spawn {
        load_started: Instant,
        progress: Progress,
        realm: String,
        session_id: String,
        account_id: i64,
        character_id: String,
        name: String,
        archetype: String,
        position: (f32, f32),
        reply: oneshot::Sender<Result<Vec<PlayerSnapshot>, String>>,
    },
    Remove {
        session_id: String,
    },
    Move {
        session_id: String,
        dx: f32,
        dy: f32,
    },
}

#[derive(Clone)]
pub struct SimulationHandle {
    commands: Sender<SimCommand>,
    events: broadcast::Sender<SimEvent>,
}

pub struct SpawnPlayerRequest {
    pub load_started: Instant,
    pub progress: Progress,
    pub realm: String,
    pub session_id: String,
    pub account_id: i64,
    pub character_id: String,
    pub name: String,
    pub archetype: String,
    pub position: (f32, f32),
}

impl SimulationHandle {
    pub fn profiles(&self, profiles: HashMap<String, Stats>) {
        let _ = self.commands.send(SimCommand::Profiles(profiles));
    }
    pub fn act(&self, session: String, action: Action) {
        let _ = self.commands.send(SimCommand::Act(session, action));
    }
    pub fn spawn(
        config: &GameConfig,
        persistence: tokio_mpsc::UnboundedSender<PersistSnapshot>,
    ) -> Self {
        let (command_tx, command_rx) = std_mpsc::channel::<SimCommand>();
        let (event_tx, _) = broadcast::channel::<SimEvent>(512);
        let thread_events = event_tx.clone();
        let world_id = config.world_id.clone();
        let bounds = WorldBounds {
            half_width: config.world_half_width,
            half_height: config.world_half_height,
        };
        let tick_rate_hz = config.tick_rate_hz;
        let view_radius = config.view_radius;
        let persist_every_ticks = config.persist_every_ticks;

        let _ = thread::Builder::new()
            .name("toph-simulation".into())
            .spawn(move || {
                run_simulation(
                    command_rx,
                    thread_events,
                    persistence,
                    world_id,
                    bounds,
                    tick_rate_hz,
                    view_radius,
                    persist_every_ticks,
                );
            });

        Self {
            commands: command_tx,
            events: event_tx,
        }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<SimEvent> {
        self.events.subscribe()
    }

    pub async fn spawn_player(
        &self,
        request: SpawnPlayerRequest,
    ) -> Result<Vec<PlayerSnapshot>, String> {
        let (reply_tx, reply_rx) = oneshot::channel();
        self.commands
            .send(SimCommand::Spawn {
                load_started: request.load_started,
                progress: request.progress,
                realm: request.realm,
                session_id: request.session_id,
                account_id: request.account_id,
                character_id: request.character_id,
                name: request.name,
                archetype: request.archetype,
                position: request.position,
                reply: reply_tx,
            })
            .map_err(|_| "simulation_unavailable".to_string())?;
        reply_rx
            .await
            .map_err(|_| "simulation_unavailable".to_string())?
    }

    pub fn remove_player(&self, session_id: String) {
        let _ = self.commands.send(SimCommand::Remove { session_id });
    }

    pub fn queue_move(&self, session_id: String, dx: f32, dy: f32) {
        let _ = self.commands.send(SimCommand::Move { session_id, dx, dy });
    }
}

#[allow(clippy::too_many_arguments)]
fn run_simulation(
    commands: std_mpsc::Receiver<SimCommand>,
    events: broadcast::Sender<SimEvent>,
    persistence: tokio_mpsc::UnboundedSender<PersistSnapshot>,
    world_id: String,
    bounds: WorldBounds,
    tick_rate_hz: u32,
    view_radius: f32,
    persist_every_ticks: u64,
) {
    let mut simulation = Simulation::new(world_id.clone(), bounds, tick_rate_hz);
    let mut combat = Combat::new(tick_rate_hz);
    let mut buffer = ProgressBuffer::default();
    let tick_duration = Duration::from_secs_f64(1.0 / tick_rate_hz.max(1) as f64);
    let mut next_tick = Instant::now() + tick_duration;

    loop {
        let now = Instant::now();
        if next_tick > now {
            thread::sleep(next_tick - now);
        }
        next_tick += tick_duration;

        loop {
            let command = match commands.try_recv() {
                Ok(command) => command,
                Err(std_mpsc::TryRecvError::Disconnected) => return,
                Err(std_mpsc::TryRecvError::Empty) => break,
            };
            match command {
                SimCommand::Profiles(profiles) => combat.profiles = profiles,
                SimCommand::Act(session, action) => combat.act(session, action),
                SimCommand::Spawn {
                    load_started,
                    progress,
                    realm,
                    session_id,
                    account_id,
                    character_id,
                    name,
                    archetype,
                    position,
                    reply,
                } => {
                    if load_started.elapsed() >= LOAD_WINDOW {
                        let _ = reply.send(Err("simulation_unavailable".into()));
                        continue;
                    }
                    let progress = buffer
                        .latest
                        .get(&character_id)
                        .cloned()
                        .unwrap_or(progress);
                    let level = progress.level;
                    if !combat.join(
                        &session_id,
                        &character_id,
                        &archetype,
                        progress,
                        simulation.tick_count(),
                    ) {
                        let _ = reply.send(Err("already_playing".into()));
                        continue;
                    }
                    buffer.disconnected.remove(&character_id);
                    simulation.spawn_player(
                        realm,
                        session_id.clone(),
                        account_id,
                        character_id,
                        name,
                        archetype,
                        level,
                        Position {
                            x: position.0,
                            y: position.1,
                        },
                    );
                    let views = simulation.visible_snapshots(view_radius);
                    let snapshots = views
                        .get(&session_id)
                        .cloned()
                        .unwrap_or_default()
                        .into_iter()
                        .map(to_protocol_snapshot)
                        .collect();
                    let _ = reply.send(Ok(snapshots));
                }
                SimCommand::Remove { session_id } => {
                    if let Some(f) = combat.fighters.get(&session_id) {
                        buffer.disconnected.insert(f.id.clone(), Instant::now());
                    }
                    combat.leave(&session_id);
                    simulation.remove_session(&session_id);
                }
                SimCommand::Move { session_id, dx, dy } => {
                    if combat.fighters.get(&session_id).is_some_and(|f| f.alive()) {
                        simulation.queue_move(&session_id, dx, dy);
                    }
                }
            }
        }

        simulation.tick();
        combat.tick(&mut simulation);
        let tick = simulation.tick_count();
        let mut views = simulation.visible_snapshots(view_radius);
        let states = simulation.players();
        let by_id: HashMap<_, _> = combat.fighters.values().map(|f| (&f.id, f)).collect();
        for state in &states {
            let session_id = state.session_id.clone();
            let view = combat.view(state);
            let progress = combat.fighters[&session_id].progress();
            if buffer.latest.get(&state.character_id) != Some(&progress) {
                buffer.latest.insert(state.character_id.clone(), progress);
                buffer.dirty.insert(state.character_id.clone());
            }
            let players = views
                .remove(&session_id)
                .unwrap_or_default()
                .into_iter()
                .map(|p| {
                    let f = by_id[&p.character_id];
                    let mut snapshot = to_protocol_snapshot(p);
                    snapshot.action_tick = f.action_tick;
                    snapshot.action.clone_from(&f.action);
                    snapshot.level = f.progress().level;
                    snapshot
                })
                .collect();
            let _ = events.send(SimEvent {
                combat: Box::new(view),
                session_id,
                tick,
                players,
            });
        }

        buffer.flush(&persistence, tick, &world_id);
        if tick.is_multiple_of(persist_every_ticks) {
            let mut worlds = HashMap::<String, Vec<PersistPlayer>>::new();
            for player in states {
                worlds.entry(player.realm).or_default().push(PersistPlayer {
                    character_id: player.character_id,
                    x: player.x,
                    y: player.y,
                });
            }
            for (realm, players) in worlds {
                let _ = persistence.send(PersistSnapshot {
                    changes: HashMap::new(),
                    confirmed: None,
                    realm,
                    world_id: world_id.clone(),
                    tick,
                    players,
                });
            }
        }
    }
}

fn to_protocol_snapshot(player: toph_simulation::VisiblePlayer) -> PlayerSnapshot {
    PlayerSnapshot {
        action_tick: 0,
        action: String::new(),
        character_id: player.character_id,
        name: player.name,
        archetype: player.archetype,
        level: player.level,
        x: player.x,
        y: player.y,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_write_retries_latest_progress_even_after_disconnect() {
        let (tx, mut rx) = tokio_mpsc::unbounded_channel();
        let mut buffer = ProgressBuffer::default();
        buffer.latest.insert(
            "hero".into(),
            Progress {
                level: 1,
                hp_percent: 100,
                mana_percent: 100,
                xp: 0,
                crystals: 0,
                potions: 0,
            },
        );
        buffer.dirty.insert("hero".into());
        buffer.flush(&tx, 1, "solmar");
        let first = rx.try_recv().unwrap();
        buffer.latest.get_mut("hero").unwrap().xp = 25;
        buffer.dirty.insert("hero".into());
        buffer
            .disconnected
            .insert("hero".into(), Instant::now() - LOAD_WINDOW);
        buffer.flush(&tx, 2, "solmar");
        assert!(rx.try_recv().is_err());
        first.confirmed.unwrap().send(vec!["hero".into()]).unwrap();
        buffer.flush(&tx, 3, "solmar");
        let latest = rx.try_recv().unwrap();
        assert_eq!(latest.changes["hero"].xp, 25);
        latest.confirmed.unwrap().send(vec!["hero".into()]).unwrap();
        buffer.flush(&tx, 4, "solmar");
        let retry = rx.try_recv().unwrap();
        assert_eq!(retry.changes["hero"].xp, 25);
        retry.confirmed.unwrap().send(vec![]).unwrap();
        buffer.flush(&tx, 5, "solmar");
        assert!(buffer.latest.is_empty());
        assert!(rx.try_recv().is_err());
    }
}

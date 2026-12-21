use std::collections::HashMap;
use std::sync::mpsc::{self as std_mpsc, Sender};
use std::thread;
use std::time::{Duration, Instant};

use tokio::sync::{broadcast, mpsc as tokio_mpsc, oneshot};
use toph_protocol::PlayerSnapshot;
use toph_simulation::{Position, Simulation, WorldBounds};

use crate::config::GameConfig;

#[derive(Debug, Clone)]
pub struct SimEvent {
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

#[derive(Debug, Clone)]
pub struct PersistSnapshot {
    pub realm: String,
    pub world_id: String,
    pub tick: u64,
    pub players: Vec<PersistPlayer>,
}

enum SimCommand {
    Spawn {
        realm: String,
        session_id: String,
        account_id: i64,
        character_id: String,
        name: String,
        archetype: String,
        level: i64,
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
    pub realm: String,
    pub session_id: String,
    pub account_id: i64,
    pub character_id: String,
    pub name: String,
    pub archetype: String,
    pub level: i64,
    pub position: (f32, f32),
}

impl SimulationHandle {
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
                realm: request.realm,
                session_id: request.session_id,
                account_id: request.account_id,
                character_id: request.character_id,
                name: request.name,
                archetype: request.archetype,
                level: request.level,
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
    let tick_duration = Duration::from_secs_f64(1.0 / tick_rate_hz.max(1) as f64);
    let mut next_tick = Instant::now() + tick_duration;

    loop {
        let now = Instant::now();
        if next_tick > now {
            thread::sleep(next_tick - now);
        }
        next_tick += tick_duration;

        while let Ok(command) = commands.try_recv() {
            match command {
                SimCommand::Spawn {
                    realm,
                    session_id,
                    account_id,
                    character_id,
                    name,
                    archetype,
                    level,
                    position,
                    reply,
                } => {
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
                    simulation.remove_session(&session_id);
                }
                SimCommand::Move { session_id, dx, dy } => {
                    simulation.queue_move(&session_id, dx, dy);
                }
            }
        }

        simulation.tick();
        let tick = simulation.tick_count();
        let views = simulation.visible_snapshots(view_radius);
        for (session_id, players) in views {
            let players = players.into_iter().map(to_protocol_snapshot).collect();
            let _ = events.send(SimEvent {
                session_id,
                tick,
                players,
            });
        }

        if tick.is_multiple_of(persist_every_ticks) {
            let mut worlds = HashMap::<String, Vec<PersistPlayer>>::new();
            for player in simulation.players() {
                worlds.entry(player.realm).or_default().push(PersistPlayer {
                    character_id: player.character_id,
                    x: player.x,
                    y: player.y,
                });
            }
            for (realm, players) in worlds {
                let _ = persistence.send(PersistSnapshot {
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
        character_id: player.character_id,
        name: player.name,
        archetype: player.archetype,
        level: player.level,
        x: player.x,
        y: player.y,
    }
}

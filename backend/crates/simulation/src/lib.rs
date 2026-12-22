use std::collections::HashMap;

use bevy_ecs::prelude::*;
use bevy_ecs::schedule::IntoScheduleConfigs;
use rayon::prelude::*;

mod solmar;
use solmar::Streets;

pub const MOVE_SPEED: f32 = 6.0;

#[derive(Component, Clone, Debug)]
pub struct Player {
    pub realm: String,
    pub session_id: String,
    pub account_id: i64,
    pub character_id: String,
    pub name: String,
    pub archetype: String,
    pub level: i64,
}

#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Position {
    pub x: f32,
    pub y: f32,
}

#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Velocity {
    pub x: f32,
    pub y: f32,
}

#[derive(Resource, Clone, Copy, Debug)]
pub struct WorldBounds {
    pub half_width: f32,
    pub half_height: f32,
}

#[derive(Resource, Clone, Copy, Debug)]
pub struct FixedDelta(pub f32);

#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct TickCounter(pub u64);

#[derive(Debug, Clone)]
pub struct MoveRequest {
    pub session_id: String,
    pub dx: f32,
    pub dy: f32,
}

#[derive(Resource, Debug, Default)]
pub struct MoveQueue {
    pub requests: Vec<MoveRequest>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlayerState {
    pub realm: String,
    pub session_id: String,
    pub character_id: String,
    pub name: String,
    pub archetype: String,
    pub level: i64,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct VisiblePlayer {
    pub character_id: String,
    pub name: String,
    pub archetype: String,
    pub level: i64,
    pub x: f32,
    pub y: f32,
}

impl From<&PlayerState> for VisiblePlayer {
    fn from(state: &PlayerState) -> Self {
        Self {
            character_id: state.character_id.clone(),
            name: state.name.clone(),
            archetype: state.archetype.clone(),
            level: state.level,
            x: state.x,
            y: state.y,
        }
    }
}

fn normalize_direction(dx: f32, dy: f32) -> (f32, f32) {
    if !dx.is_finite() || !dy.is_finite() {
        return (0.0, 0.0);
    }
    let length = (dx * dx + dy * dy).sqrt();
    if length <= 1e-6 {
        return (0.0, 0.0);
    }
    let scale = length.min(1.0) / length;
    (dx * scale, dy * scale)
}

fn apply_inputs(mut queue: ResMut<MoveQueue>, mut players: Query<(&Player, &mut Velocity)>) {
    let requests = std::mem::take(&mut queue.requests);
    for request in requests {
        let (dx, dy) = normalize_direction(request.dx, request.dy);
        for (player, mut velocity) in players.iter_mut() {
            if player.session_id == request.session_id {
                velocity.x = dx * MOVE_SPEED;
                velocity.y = dy * MOVE_SPEED;
            }
        }
    }
}

fn integrate_movement(
    delta: Res<FixedDelta>,
    streets: Res<Streets>,
    mut players: Query<(&mut Position, &Velocity)>,
) {
    for (mut position, velocity) in players.iter_mut() {
        if velocity.x != 0.0 || velocity.y != 0.0 {
            streets.advance(&mut position, velocity.x * delta.0, velocity.y * delta.0);
        }
    }
}

fn clamp_positions(bounds: Res<WorldBounds>, mut players: Query<&mut Position>) {
    for mut position in players.iter_mut() {
        position.x = position.x.clamp(-bounds.half_width, bounds.half_width);
        position.y = position.y.clamp(-bounds.half_height, bounds.half_height);
    }
}

fn advance_tick(mut tick: ResMut<TickCounter>) {
    tick.0 = tick.0.saturating_add(1);
}

pub struct Simulation {
    world: World,
    schedule: Schedule,
    entities: HashMap<String, Entity>,
    pub world_id: String,
}

impl Simulation {
    pub fn new(world_id: impl Into<String>, bounds: WorldBounds, tick_rate_hz: u32) -> Self {
        let mut world = World::new();
        let world_id = world_id.into();
        world.insert_resource(Streets::for_world(&world_id));
        world.insert_resource(bounds);
        world.insert_resource(FixedDelta(1.0 / tick_rate_hz.max(1) as f32));
        world.insert_resource(TickCounter(0));
        world.insert_resource(MoveQueue::default());

        let mut schedule = Schedule::default();
        schedule.add_systems(
            (
                apply_inputs,
                integrate_movement,
                clamp_positions,
                advance_tick,
            )
                .chain(),
        );

        Self {
            world,
            schedule,
            entities: HashMap::new(),
            world_id,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn spawn_player(
        &mut self,
        realm: String,
        session_id: String,
        account_id: i64,
        character_id: String,
        name: String,
        archetype: String,
        level: i64,
        position: Position,
    ) -> Entity {
        if let Some(entity) = self.entities.remove(&session_id) {
            let _ = self.world.despawn(entity);
        }
        let position = if self
            .world
            .resource::<Streets>()
            .free(position.x, position.y)
        {
            position
        } else {
            Position::default()
        };
        let entity = self
            .world
            .spawn((
                Player {
                    realm,
                    session_id: session_id.clone(),
                    account_id,
                    character_id,
                    name,
                    archetype,
                    level,
                },
                position,
                Velocity::default(),
            ))
            .id();
        self.entities.insert(session_id, entity);
        entity
    }

    pub fn remove_session(&mut self, session_id: &str) -> bool {
        if let Some(entity) = self.entities.remove(session_id) {
            let _ = self.world.despawn(entity);
            true
        } else {
            false
        }
    }

    pub fn queue_move(&mut self, session_id: &str, dx: f32, dy: f32) {
        if !self.entities.contains_key(session_id) {
            return;
        }
        self.world
            .resource_mut::<MoveQueue>()
            .requests
            .push(MoveRequest {
                session_id: session_id.to_string(),
                dx,
                dy,
            });
    }

    pub fn tick(&mut self) {
        self.schedule.run(&mut self.world);
    }

    pub fn tick_count(&self) -> u64 {
        self.world.resource::<TickCounter>().0
    }

    pub fn clear_path(&self, from: (f32, f32), to: (f32, f32)) -> bool {
        let streets = self.world.resource::<Streets>();
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let steps = (dx.hypot(dy) * 4.).ceil() as u32;
        (1..=steps).all(|n| {
            let t = n as f32 / steps as f32;
            streets.free(from.0 + dx * t, from.1 + dy * t)
        })
    }

    pub fn players(&mut self) -> Vec<PlayerState> {
        let mut query = self.world.query::<(&Player, &Position)>();
        let mut states: Vec<PlayerState> = query
            .iter(&self.world)
            .map(|(player, position)| PlayerState {
                realm: player.realm.clone(),
                session_id: player.session_id.clone(),
                character_id: player.character_id.clone(),
                name: player.name.clone(),
                archetype: player.archetype.clone(),
                level: player.level,
                x: position.x,
                y: position.y,
            })
            .collect();
        states.sort_by(|left, right| left.character_id.cmp(&right.character_id));
        states
    }

    pub fn position_for_character(&mut self, character_id: &str) -> Option<Position> {
        let mut query = self.world.query::<(&Player, &Position)>();
        query
            .iter(&self.world)
            .find(|(player, _)| player.character_id == character_id)
            .map(|(_, position)| *position)
    }

    /// Computes interest sets for every session in parallel with Rayon.
    pub fn visible_snapshots(&mut self, radius: f32) -> HashMap<String, Vec<VisiblePlayer>> {
        let states = self.players();
        let radius_squared = radius.max(0.0) * radius.max(0.0);
        let computed: Vec<(String, Vec<VisiblePlayer>)> = states
            .par_iter()
            .map(|viewer| {
                let visible = states
                    .iter()
                    .filter(|other| {
                        if other.realm != viewer.realm {
                            return false;
                        }
                        if other.session_id == viewer.session_id {
                            return true;
                        }
                        let dx = other.x - viewer.x;
                        let dy = other.y - viewer.y;
                        dx * dx + dy * dy <= radius_squared
                    })
                    .map(VisiblePlayer::from)
                    .collect::<Vec<_>>();
                (viewer.session_id.clone(), visible)
            })
            .collect();
        computed.into_iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn simulation() -> Simulation {
        Simulation::new(
            "verdalva",
            WorldBounds {
                half_width: 10.0,
                half_height: 10.0,
            },
            20,
        )
    }

    #[test]
    fn movement_tick_applies_input_and_clamps_bounds() {
        let mut sim = simulation();
        sim.spawn_player(
            String::new(),
            "session-1".into(),
            1,
            "char-1".into(),
            "Asta".into(),
            "warrior".into(),
            1,
            Position { x: 0.0, y: 0.0 },
        );
        sim.queue_move("session-1", 1.0, 0.0);
        for _ in 0..10 {
            sim.tick();
        }
        let states = sim.players();
        assert_eq!(sim.tick_count(), 10);
        assert!((states[0].x - 3.0).abs() < 0.001);
        assert_eq!(states[0].y, 0.0);

        sim.queue_move("session-1", 1.0, 1.0);
        for _ in 0..100 {
            sim.tick();
        }
        let states = sim.players();
        assert_eq!(states[0].x, 10.0);
        assert_eq!(states[0].y, 10.0);
    }

    #[test]
    fn removing_session_removes_player() {
        let mut sim = simulation();
        sim.spawn_player(
            String::new(),
            "session-1".into(),
            1,
            "char-1".into(),
            "Asta".into(),
            "warrior".into(),
            1,
            Position::default(),
        );
        assert!(sim.remove_session("session-1"));
        assert!(!sim.remove_session("session-1"));
        assert!(sim.players().is_empty());
    }

    #[test]
    fn rayons_visibility_filters_by_radius() {
        let mut sim = simulation();
        sim.spawn_player(
            String::new(),
            "session-1".into(),
            1,
            "char-1".into(),
            "Asta".into(),
            "warrior".into(),
            1,
            Position { x: 0.0, y: 0.0 },
        );
        sim.spawn_player(
            String::new(),
            "session-2".into(),
            1,
            "char-2".into(),
            "Bela".into(),
            "archer".into(),
            2,
            Position { x: 5.0, y: 0.0 },
        );
        sim.spawn_player(
            String::new(),
            "session-3".into(),
            1,
            "char-3".into(),
            "Caio".into(),
            "wizard".into(),
            3,
            Position { x: 50.0, y: 0.0 },
        );
        sim.spawn_player(
            "other".into(),
            "remote".into(),
            2,
            "char-4".into(),
            "Other".into(),
            "archer".into(),
            1,
            Position::default(),
        );
        let snapshots = sim.visible_snapshots(10.0);
        assert_eq!(snapshots["remote"].len(), 1);
        let first = snapshots.get("session-1").unwrap();
        assert_eq!(first.len(), 2);
        assert!(first.iter().any(|player| player.character_id == "char-1"));
        assert!(first.iter().any(|player| player.character_id == "char-2"));
        let third = snapshots.get("session-3").unwrap();
        assert_eq!(third.len(), 1);
        assert_eq!(third[0].character_id, "char-3");
    }
}

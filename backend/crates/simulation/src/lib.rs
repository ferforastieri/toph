use bevy::curve::{Curve, Ease, FunctionCurve, Interval};
use bevy::ecs::entity::{EntityMapper, MapEntities};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

pub mod world;
pub use world::*;

/// Player (and replicated entity) position on the playable XZ plane. The vertical
/// coordinate comes from [`ground_height`] on the client.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, Reflect)]
pub struct Position {
    pub x: f32,
    pub z: f32,
}

impl Position {
    pub fn new(x: f32, z: f32) -> Self {
        Self { x, z }
    }

    pub fn distance(self, other: Position) -> f32 {
        (self.x - other.x).hypot(self.z - other.z)
    }

    pub fn direction_to(self, other: Position) -> (f32, f32) {
        let dx = other.x - self.x;
        let dz = other.z - self.z;
        let length = (dx * dx + dz * dz).sqrt();
        if length <= 1e-5 {
            (0.0, 0.0)
        } else {
            (dx / length, dz / length)
        }
    }
}

impl Ease for Position {
    fn interpolating_curve_unbounded(start: Self, end: Self) -> impl Curve<Self> {
        FunctionCurve::new(Interval::UNIT, move |t| Position {
            x: start.x + (end.x - start.x) * t,
            z: start.z + (end.z - start.z) * t,
        })
    }
}

/// Per-tick player input. `x`/`z` are in {-1, 0, 1} in world space so the
/// server can predict movement without knowing the client camera yaw.
#[derive(Serialize, Deserialize, Debug, Default, PartialEq, Eq, Clone, Reflect)]
pub struct PlayerInput {
    pub x: i8,
    pub z: i8,
    pub sprint: bool,
    pub attack: bool,
    pub skill: bool,
    pub interact: bool,
    pub drink: bool,
}

impl PlayerInput {
    pub fn moving(&self) -> bool {
        self.x != 0 || self.z != 0
    }
}

impl MapEntities for PlayerInput {
    fn map_entities<M: EntityMapper>(&mut self, _entity_mapper: &mut M) {}
}

/// Moves a player for exactly one fixed tick using the shared collision map.
/// This is the single movement rule used by both server authority and client
/// prediction/rollback.
pub fn apply_player_input(world: &WorldMap, position: &mut Position, input: &PlayerInput) {
    let x = f32::from(input.x.clamp(-1, 1));
    let z = f32::from(input.z.clamp(-1, 1));
    if x == 0.0 && z == 0.0 {
        return;
    }
    let length = (x * x + z * z).sqrt();
    let speed = if input.sprint {
        SPRINT_SPEED
    } else {
        WALK_SPEED
    };
    let next = Position {
        x: position.x + x / length * speed * TICK_DELTA,
        z: position.z + z / length * speed * TICK_DELTA,
    };
    *position = world.resolve_collision(next, PLAYER_RADIUS);
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthRequest {
    pub ticket: String,
    pub character_id: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum AuthResult {
    Ok(AuthSuccess),
    Error { code: String },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AuthSuccess {
    pub character_id: String,
    pub name: String,
    pub archetype: String,
    pub world_id: String,
    pub world_name: String,
    pub server_time_tick: u64,
    pub tick_rate_hz: u32,
    pub position: Position,
    pub level: i32,
    pub hp: i32,
    pub max_hp: i32,
    pub mana: i32,
    pub max_mana: i32,
    pub xp: i64,
    pub xp_next: i64,
    pub crystals: i64,
    pub potions: i64,
}

#[derive(Component, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerIdentity {
    pub character_id: String,
    pub name: String,
    pub archetype: String,
}

#[derive(Component, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerVitals {
    pub level: i32,
    pub hp: i32,
    pub max_hp: i32,
    pub mana: i32,
    pub max_mana: i32,
    pub xp: i64,
    pub xp_next: i64,
    pub crystals: i64,
    pub potions: i64,
    pub alive: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum ActionKind {
    #[default]
    None = 0,
    Attack = 1,
    Skill = 2,
    Hit = 3,
    Die = 4,
    Collect = 5,
    Drink = 6,
    LevelUp = 7,
}

#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerAction {
    pub kind: ActionKind,
    pub seq: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MobKind {
    Sombra,
}

#[derive(Component, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobInfo {
    pub kind: MobKind,
    pub level: u32,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobHealth {
    pub hp: i32,
    pub max_hp: i32,
    pub alive: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NodeKind {
    Crystal,
    Herb,
}

#[derive(Component, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NodeInfo {
    pub index: u32,
    pub kind: NodeKind,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NodeReady(pub bool);

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LootInfo {
    pub xp: i64,
    pub crystals: i64,
    pub potions: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GameEvent {
    Notice { text: String, tone: NoticeTone },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NoticeTone {
    Info,
    Loot,
    Combat,
    Error,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_solmar_world_is_valid() {
        let world = WorldMap::solmar();
        assert_eq!(world.id, "solmar");
        let spawn = world.spawn();
        assert!(world.is_free(spawn.x, spawn.z, PLAYER_RADIUS));
        assert!(!world.mobs.is_empty());
        assert!(!world.nodes.is_empty());
        assert!(!world.props.is_empty());
    }

    #[test]
    fn movement_is_normalized_and_uses_fixed_tick() {
        let world = WorldMap::solmar();
        let mut position = Position::new(0.0, 10.5);
        let input = PlayerInput {
            x: 1,
            z: 1,
            ..default()
        };
        let start = position;
        for _ in 0..10 {
            apply_player_input(&world, &mut position, &input);
        }
        let moved = start.distance(position);
        let expected = WALK_SPEED * TICK_DELTA * 10.0;
        assert!(
            (moved - expected).abs() < 0.01,
            "moved {moved}, expected {expected}"
        );
    }

    #[test]
    fn sprint_is_faster_than_walk() {
        let world = WorldMap::solmar();
        let start = Position::new(0.0, 10.5);
        let mut walk = start;
        let mut sprint = start;
        for _ in 0..30 {
            apply_player_input(&world, &mut walk, &PlayerInput { x: 1, ..default() });
            apply_player_input(
                &world,
                &mut sprint,
                &PlayerInput {
                    x: 1,
                    sprint: true,
                    ..default()
                },
            );
        }
        assert!(sprint.x - start.x > walk.x - start.x + 0.5);
    }

    #[test]
    fn collision_keeps_player_out_of_well_and_bounds() {
        let world = WorldMap::solmar();
        let pushed = world.resolve_collision(Position::new(0.5, 0.0), PLAYER_RADIUS);
        assert!(
            (pushed.x * pushed.x + pushed.z * pushed.z).sqrt() >= 2.15,
            "pushed position {pushed:?}"
        );
        let edge = world.resolve_collision(Position::new(100.0, 0.0), PLAYER_RADIUS);
        assert!(edge.x <= world.bounds_radius - PLAYER_RADIUS + 0.01);
    }

    #[test]
    fn gate_box_pushes_player_out() {
        let world = WorldMap::solmar();
        let gate = world
            .props
            .iter()
            .find(|prop| prop.kind == "gate")
            .expect("gate prop");
        let pushed = world.resolve_collision(Position::new(gate.x, gate.z + 0.5), PLAYER_RADIUS);
        assert!(pushed.z > gate.z + 0.5, "pushed {pushed:?}");
    }

    #[test]
    fn terrain_is_flat_in_the_plaza_and_drops_into_water_at_shore() {
        assert!((ground_height(0.0, 0.0) - 0.03).abs() < 0.02);
        assert!(ground_height(44.0, 0.0) < WATER_LEVEL);
    }
}

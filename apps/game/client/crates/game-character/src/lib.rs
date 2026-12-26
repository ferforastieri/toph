mod animations;
use animations::*;
mod materials;
use materials::*;
mod actors;
use actors::*;
mod resources;
use resources::*;
mod loot;
use loot::*;
mod movement;
use movement::*;
mod nameplates;
use nameplates::*;
use std::time::Duration;

use bevy::animation::RepeatAnimation;
use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;
use toph_game_assets::{FontAssets, HERO_MODEL, SceneAssets, gltf_animation};
use toph_game_core::theme;
use toph_game_core::{
    ActionKind, CameraOrbit, Controlled, Interpolated, LootInfo, MobHealth, MobInfo, NodeInfo,
    NodeKind, NodeReady, PlayerAction, PlayerIdentity, PlayerVitals, Position, Predicted,
    ground_height,
};

const MODEL_YAW_OFFSET: f32 = 0.0;
const HERO_SCALE: f32 = 0.92;

#[derive(Resource, Clone)]
pub struct KnightAnimations {
    graph: Handle<AnimationGraph>,
    idle: AnimationNodeIndex,
    walk: AnimationNodeIndex,
    run: AnimationNodeIndex,
    attack: AnimationNodeIndex,
    skill: AnimationNodeIndex,
    hit: AnimationNodeIndex,
    die: AnimationNodeIndex,
    collect: AnimationNodeIndex,
    drink: AnimationNodeIndex,
    levelup: AnimationNodeIndex,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum VisualKind {
    Player,
    Mob,
}

#[derive(Component)]
struct HeroScene {
    owner: Entity,
    kind: VisualKind,
}

#[derive(Component)]
struct BoundAnimation {
    owner: Entity,
    kind: VisualKind,
    action_seq: u32,
    current: AnimId,
    one_shot: bool,
    dead: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum AnimId {
    None,
    Idle,
    Walk,
    Run,
    Attack,
    Skill,
    Hit,
    Die,
    Collect,
    Drink,
    LevelUp,
}

impl AnimId {
    fn index(self, animations: &KnightAnimations) -> Option<AnimationNodeIndex> {
        Some(match self {
            AnimId::None => return None,
            AnimId::Idle => animations.idle,
            AnimId::Walk => animations.walk,
            AnimId::Run => animations.run,
            AnimId::Attack => animations.attack,
            AnimId::Skill => animations.skill,
            AnimId::Hit => animations.hit,
            AnimId::Die => animations.die,
            AnimId::Collect => animations.collect,
            AnimId::Drink => animations.drink,
            AnimId::LevelUp => animations.levelup,
        })
    }
}

impl From<ActionKind> for AnimId {
    fn from(kind: ActionKind) -> Self {
        match kind {
            ActionKind::None => AnimId::None,
            ActionKind::Attack => AnimId::Attack,
            ActionKind::Skill => AnimId::Skill,
            ActionKind::Hit => AnimId::Hit,
            ActionKind::Die => AnimId::Die,
            ActionKind::Collect => AnimId::Collect,
            ActionKind::Drink => AnimId::Drink,
            ActionKind::LevelUp => AnimId::LevelUp,
        }
    }
}

#[derive(Component)]
struct VisualRoot {
    yaw: f32,
    last: Position,
    speed: f32,
}

#[derive(Component)]
struct PlayerVisual;

#[derive(Component)]
struct MobVisual;

#[derive(Component)]
struct NodeVisual {
    full: Entity,
    depleted: Entity,
}

#[derive(Component)]
struct NameplateLabel {
    owner: Entity,
    kind: VisualKind,
}

#[derive(Component)]
struct ShadowBlob;

#[derive(Component)]
struct LootVisual;

#[derive(Component)]
struct LootBob {
    base: f32,
    phase: f32,
}

#[derive(Component)]
struct LootSpin;

#[derive(Resource)]
struct VisualAssets {
    shadow_mesh: Handle<Mesh>,
    shadow_material: Handle<StandardMaterial>,
    ghost_material: Handle<StandardMaterial>,
    crystal_material: Handle<StandardMaterial>,
    crystal_core: Handle<StandardMaterial>,
    herb_material: Handle<StandardMaterial>,
    flower_material: Handle<StandardMaterial>,
    depleted_material: Handle<StandardMaterial>,
    loot_material: Handle<StandardMaterial>,
    unit_sphere: Handle<Mesh>,
    unit_cube: Handle<Mesh>,
    unit_cylinder: Handle<Mesh>,
    unit_cone: Handle<Mesh>,
}

pub struct GameCharacterPlugin;

impl Plugin for GameCharacterPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, build_animations)
            .add_systems(Startup, build_visual_assets)
            .add_systems(
                Update,
                (
                    spawn_player_visual,
                    spawn_mob_visual,
                    spawn_node_visual,
                    spawn_loot_visual,
                    update_node_visuals,
                    sync_visual_roots,
                    update_local_visibility,
                    update_nameplates,
                    animate_loot,
                )
                    .chain(),
            )
            .add_systems(Update, animate_characters)
            .add_observer(bind_animation_player);
    }
}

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

fn build_animations(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    let clips = [
        (36, "idle"),    // Idle
        (72, "walk"),    // Walking_A
        (48, "run"),     // Running_A
        (1, "attack"),   // 1H_Melee_Attack_Slice_Diagonal
        (61, "skill"),   // Spellcast_Raise
        (34, "hit"),     // Hit_A
        (23, "die"),     // Death_A
        (37, "collect"), // Interact
        (71, "drink"),   // Use_Item
        (22, "levelup"), // Cheer
    ];
    let handles: Vec<_> = clips
        .iter()
        .map(|(index, _)| asset_server.load(gltf_animation(HERO_MODEL, *index)))
        .collect();
    let mut graph = AnimationGraph::new();
    let root = graph.root;
    let nodes: Vec<AnimationNodeIndex> = graph.add_clips(handles, 1.0, root).collect();
    let animations = KnightAnimations {
        graph: graphs.add(graph),
        idle: nodes[0],
        walk: nodes[1],
        run: nodes[2],
        attack: nodes[3],
        skill: nodes[4],
        hit: nodes[5],
        die: nodes[6],
        collect: nodes[7],
        drink: nodes[8],
        levelup: nodes[9],
    };
    commands.insert_resource(animations);
}

fn build_visual_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let shadow_mesh = meshes.add(Cylinder::new(1.0, 0.02));
    let shadow_material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.0, 0.03, 0.03, 0.42),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let ghost_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.16, 0.42, 0.52),
        emissive: LinearRgba::new(0.02, 0.16, 0.22, 1.0),
        metallic: 0.15,
        perceptual_roughness: 0.55,
        ..default()
    });
    let crystal_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.30, 0.86, 0.92),
        emissive: LinearRgba::new(0.15, 0.8, 0.95, 1.0),
        perceptual_roughness: 0.2,
        metallic: 0.1,
        ..default()
    });
    let crystal_core = materials.add(StandardMaterial {
        base_color: theme::GOLD,
        emissive: LinearRgba::new(1.2, 0.8, 0.3, 1.0),
        unlit: true,
        ..default()
    });
    let herb_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.20, 0.66, 0.34),
        emissive: LinearRgba::new(0.02, 0.12, 0.04, 1.0),
        perceptual_roughness: 0.85,
        ..default()
    });
    let flower_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.45, 0.72),
        emissive: LinearRgba::new(0.45, 0.08, 0.25, 1.0),
        unlit: true,
        ..default()
    });
    let depleted_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.34, 0.32, 0.28),
        perceptual_roughness: 0.95,
        ..default()
    });
    let loot_material = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.86, 0.42),
        emissive: LinearRgba::new(2.0, 1.25, 0.35, 1.0),
        perceptual_roughness: 0.25,
        metallic: 0.4,
        ..default()
    });
    commands.insert_resource(VisualAssets {
        shadow_mesh,
        shadow_material,
        ghost_material,
        crystal_material,
        crystal_core,
        herb_material,
        flower_material,
        depleted_material,
        loot_material,
        unit_sphere: meshes.add(Sphere::new(0.5).mesh().uv(14, 10)),
        unit_cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        unit_cylinder: meshes.add(Cylinder::new(0.5, 1.0)),
        unit_cone: meshes.add(Cone::new(0.5, 1.0)),
    });
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn spawn_player_visual(
    mut commands: Commands,
    scenes: Res<SceneAssets>,
    fonts: Res<FontAssets>,
    visuals: Res<VisualAssets>,
    players: Query<
        (Entity, &Position, &PlayerIdentity, &PlayerVitals),
        (
            Without<PlayerVisual>,
            Or<(With<Predicted>, With<Interpolated>)>,
        ),
    >,
) {
    for (entity, position, identity, vitals) in &players {
        let y = ground_height(position.x, position.z);
        commands
            .entity(entity)
            .insert((
                PlayerVisual,
                Transform::from_xyz(position.x, y, position.z),
                GlobalTransform::default(),
                Visibility::default(),
                VisualRoot {
                    yaw: std::f32::consts::PI,
                    last: *position,
                    speed: 0.0,
                },
            ))
            .with_children(|parent| {
                parent.spawn((
                    WorldAssetRoot(scenes.knight.clone()),
                    HeroScene {
                        owner: entity,
                        kind: VisualKind::Player,
                    },
                    Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::splat(HERO_SCALE)),
                ));
                parent.spawn((
                    Mesh3d(visuals.shadow_mesh.clone()),
                    MeshMaterial3d(visuals.shadow_material.clone()),
                    Transform::from_xyz(0.0, 0.035, 0.0).with_scale(Vec3::new(0.62, 1.0, 0.62)),
                    ShadowBlob,
                ));
            });
        commands.spawn((
            NameplateLabel {
                owner: entity,
                kind: VisualKind::Player,
            },
            Node {
                position_type: PositionType::Absolute,
                width: px(340.0),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Text::new(format!("{} · Nv. {}", identity.name, vitals.level)),
            TextFont {
                font: fonts.display_bold.clone().into(),
                font_size: FontSize::Px(15.0),
                ..default()
            },
            TextColor(theme::PARCHMENT),
            TextShadow::default(),
            ZIndex(-1),
        ));
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn spawn_mob_visual(
    mut commands: Commands,
    scenes: Res<SceneAssets>,
    fonts: Res<FontAssets>,
    visuals: Res<VisualAssets>,
    mobs: Query<(Entity, &Position, &MobInfo), (Without<MobVisual>, Without<PlayerVisual>)>,
) {
    for (entity, position, info) in &mobs {
        let y = ground_height(position.x, position.z);
        let initial_yaw = (-position.x).atan2(-position.z);
        commands
            .entity(entity)
            .insert((
                MobVisual,
                Transform::from_xyz(position.x, y, position.z)
                    .with_rotation(Quat::from_rotation_y(initial_yaw + MODEL_YAW_OFFSET)),
                GlobalTransform::default(),
                Visibility::default(),
                VisualRoot {
                    yaw: initial_yaw,
                    last: *position,
                    speed: 0.0,
                },
            ))
            .with_children(|parent| {
                parent.spawn((
                    WorldAssetRoot(scenes.knight.clone()),
                    HeroScene {
                        owner: entity,
                        kind: VisualKind::Mob,
                    },
                    Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::splat(HERO_SCALE * 1.06)),
                ));
                parent.spawn((
                    Mesh3d(visuals.shadow_mesh.clone()),
                    MeshMaterial3d(visuals.shadow_material.clone()),
                    Transform::from_xyz(0.0, 0.035, 0.0).with_scale(Vec3::new(0.68, 1.0, 0.68)),
                    ShadowBlob,
                ));
            });
        commands.spawn((
            NameplateLabel {
                owner: entity,
                kind: VisualKind::Mob,
            },
            Node {
                position_type: PositionType::Absolute,
                width: px(260.0),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Text::new(format!("Sombra · Nv. {}", info.level)),
            TextFont {
                font: fonts.display.clone().into(),
                font_size: FontSize::Px(14.0),
                ..default()
            },
            TextColor(Color::srgb(0.82, 0.90, 0.97)),
            TextShadow::default(),
            ZIndex(-1),
        ));
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn spawn_node_visual(
    mut commands: Commands,
    visuals: Res<VisualAssets>,
    nodes: Query<
        (Entity, &Position, &NodeInfo, &NodeReady),
        (
            Without<NodeVisual>,
            Without<PlayerVisual>,
            Without<MobVisual>,
        ),
    >,
) {
    for (entity, position, info, ready) in &nodes {
        let y = ground_height(position.x, position.z);
        let full_visibility = if ready.0 {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        let depleted_visibility = if ready.0 {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
        let mut full = Entity::PLACEHOLDER;
        let mut depleted = Entity::PLACEHOLDER;
        commands
            .entity(entity)
            .insert((
                NodeVisual { full, depleted },
                Transform::from_xyz(position.x, y, position.z),
                GlobalTransform::default(),
                Visibility::default(),
            ))
            .with_children(|parent| {
                full = parent
                    .spawn((Transform::default(), full_visibility))
                    .with_children(|full| match info.kind {
                        NodeKind::Crystal => {
                            for (i, (x, z, scale, yaw)) in [
                                (0.0, 0.0, (0.52, 1.5, 0.52), 0.2),
                                (0.38, 0.12, (0.3, 0.95, 0.3), 0.9),
                                (-0.32, -0.2, (0.26, 0.8, 0.26), 2.0),
                                (0.05, -0.42, (0.22, 0.65, 0.22), 2.8),
                                (-0.25, 0.35, (0.2, 0.6, 0.2), 4.0),
                            ]
                            .into_iter()
                            .enumerate()
                            {
                                let material = if i == 0 {
                                    &visuals.crystal_core
                                } else {
                                    &visuals.crystal_material
                                };
                                full.spawn((
                                    Mesh3d(visuals.unit_cone.clone()),
                                    MeshMaterial3d(material.clone()),
                                    Transform::from_xyz(x, 0.75 * scale.1, z)
                                        .with_rotation(Quat::from_rotation_y(yaw))
                                        .with_scale(Vec3::new(scale.0, scale.1, scale.0)),
                                ));
                            }
                            full.spawn((
                                Mesh3d(visuals.unit_cylinder.clone()),
                                MeshMaterial3d(visuals.depleted_material.clone()),
                                Transform::from_xyz(0.0, 0.12, 0.0)
                                    .with_scale(Vec3::new(1.35, 0.22, 1.35)),
                            ));
                        }
                        NodeKind::Herb => {
                            full.spawn((
                                Mesh3d(visuals.unit_cylinder.clone()),
                                MeshMaterial3d(visuals.herb_material.clone()),
                                Transform::from_xyz(0.0, 0.42, 0.0)
                                    .with_scale(Vec3::new(0.12, 0.8, 0.12)),
                            ));
                            for (x, z, yaw, scale) in [
                                (0.28, 0.05, 0.4, 0.62),
                                (-0.27, 0.08, -0.5, 0.56),
                                (0.04, 0.3, 1.4, 0.52),
                                (-0.02, -0.26, 2.8, 0.5),
                            ] {
                                full.spawn((
                                    Mesh3d(visuals.unit_sphere.clone()),
                                    MeshMaterial3d(visuals.herb_material.clone()),
                                    Transform::from_xyz(x, 0.55, z)
                                        .with_rotation(Quat::from_rotation_y(yaw))
                                        .with_scale(Vec3::new(scale, 0.14, scale * 0.62)),
                                ));
                            }
                            full.spawn((
                                Mesh3d(visuals.unit_sphere.clone()),
                                MeshMaterial3d(visuals.flower_material.clone()),
                                Transform::from_xyz(0.0, 0.98, 0.0).with_scale(Vec3::splat(0.34)),
                            ));
                        }
                    })
                    .id();
                depleted = parent
                    .spawn((
                        Mesh3d(visuals.unit_cylinder.clone()),
                        MeshMaterial3d(visuals.depleted_material.clone()),
                        Transform::from_xyz(0.0, 0.08, 0.0).with_scale(Vec3::new(1.2, 0.16, 1.2)),
                        depleted_visibility,
                    ))
                    .id();
            });
        commands
            .entity(entity)
            .insert(NodeVisual { full, depleted });
    }
}

#[allow(clippy::type_complexity)]
fn spawn_loot_visual(
    mut commands: Commands,
    visuals: Res<VisualAssets>,
    loot: Query<(Entity, &Position), (With<LootInfo>, Without<LootVisual>)>,
) {
    for (entity, position) in &loot {
        let y = ground_height(position.x, position.z);
        let phase = position.x * 0.7 + position.z * 0.3;
        commands
            .entity(entity)
            .insert((
                LootVisual,
                Transform::from_xyz(position.x, y, position.z),
                GlobalTransform::default(),
                Visibility::default(),
            ))
            .with_children(|parent| {
                parent.spawn((
                    Mesh3d(visuals.unit_sphere.clone()),
                    MeshMaterial3d(visuals.loot_material.clone()),
                    Transform::from_xyz(0.0, 0.65, 0.0).with_scale(Vec3::splat(0.46)),
                    LootBob { base: 0.65, phase },
                ));
                parent.spawn((
                    Mesh3d(visuals.unit_cube.clone()),
                    MeshMaterial3d(visuals.crystal_core.clone()),
                    Transform::from_xyz(0.0, 0.65, 0.0)
                        .with_rotation(Quat::from_rotation_x(0.78))
                        .with_scale(Vec3::new(0.82, 0.045, 0.82)),
                    LootSpin,
                ));
            });
    }
}

fn update_node_visuals(
    nodes: Query<(&NodeReady, &NodeVisual)>,
    mut visibilities: Query<&mut Visibility>,
) {
    for (ready, visual) in &nodes {
        if let Ok(mut full) = visibilities.get_mut(visual.full) {
            *full = if ready.0 {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
        }
        if let Ok(mut depleted) = visibilities.get_mut(visual.depleted) {
            *depleted = if ready.0 {
                Visibility::Hidden
            } else {
                Visibility::Visible
            };
        }
    }
}

fn sync_visual_roots(
    time: Res<Time>,
    mut roots: Query<(&mut Transform, &mut VisualRoot, &Position)>,
) {
    let dt = time.delta_secs().max(0.0001);
    for (mut transform, mut root, position) in &mut roots {
        let delta = Position::new(position.x - root.last.x, position.z - root.last.z);
        let distance = delta.x.hypot(delta.z);
        let instant_speed = distance / dt;
        root.speed = root.speed * 0.7 + instant_speed.min(12.0) * 0.3;
        if distance > 0.001 {
            let target_yaw = delta.x.atan2(delta.z);
            let mut diff = target_yaw - root.yaw;
            while diff > std::f32::consts::PI {
                diff -= std::f32::consts::TAU;
            }
            while diff < -std::f32::consts::PI {
                diff += std::f32::consts::TAU;
            }
            root.yaw += diff * (1.0 - (-dt * 14.0).exp());
            root.last = *position;
        } else if distance > 0.0 {
            root.last = *position;
        }
        let y = ground_height(position.x, position.z);
        transform.translation = Vec3::new(position.x, y, position.z);
        transform.rotation = Quat::from_rotation_y(root.yaw + MODEL_YAW_OFFSET);
    }
}

fn update_local_visibility(
    orbit: Res<CameraOrbit>,
    mut locals: Query<&mut Visibility, (With<PlayerVisual>, With<Predicted>)>,
) {
    let visible = if orbit.first_person {
        Visibility::Hidden
    } else {
        Visibility::Visible
    };
    for mut visibility in &mut locals {
        if *visibility != visible {
            *visibility = visible;
        }
    }
}

#[allow(clippy::type_complexity)]
fn update_nameplates(
    mut commands: Commands,
    orbit: Res<CameraOrbit>,
    camera: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    players: Query<(
        &PlayerIdentity,
        &PlayerVitals,
        &Position,
        Option<&Controlled>,
    )>,
    mobs: Query<(&MobInfo, &MobHealth, &Position)>,
    mut labels: Query<(
        Entity,
        &NameplateLabel,
        &mut Node,
        &mut Text,
        &mut TextColor,
        &mut Visibility,
    )>,
) {
    let Ok((camera, camera_transform)) = camera.single() else {
        return;
    };
    for (label_entity, label, mut node, mut text, mut color, mut visibility) in &mut labels {
        let (world_position, label_text, label_color) = match label.kind {
            VisualKind::Player => {
                let Ok((identity, vitals, position, controlled)) = players.get(label.owner) else {
                    commands.entity(label_entity).despawn();
                    continue;
                };
                if orbit.first_person && controlled.is_some() {
                    *visibility = Visibility::Hidden;
                    continue;
                }
                (
                    Vec3::new(
                        position.x,
                        ground_height(position.x, position.z) + 2.35,
                        position.z,
                    ),
                    format!(
                        "{} · Nv. {} · {} PV",
                        identity.name,
                        vitals.level,
                        vitals.hp.max(0)
                    ),
                    theme::PARCHMENT,
                )
            }
            VisualKind::Mob => {
                let Ok((info, health, position)) = mobs.get(label.owner) else {
                    commands.entity(label_entity).despawn();
                    continue;
                };
                if !health.alive {
                    *visibility = Visibility::Hidden;
                    continue;
                }
                (
                    Vec3::new(
                        position.x,
                        ground_height(position.x, position.z) + 2.35,
                        position.z,
                    ),
                    format!("Sombra · Nv. {} · {} PV", info.level, health.hp.max(0)),
                    Color::srgb(0.82, 0.90, 0.97),
                )
            }
        };
        let Ok(screen) = camera.world_to_viewport(camera_transform, world_position) else {
            *visibility = Visibility::Hidden;
            continue;
        };
        if **text != label_text {
            **text = label_text;
        }
        color.0 = label_color;
        *visibility = Visibility::Visible;
        let half_width = if label.kind == VisualKind::Player {
            170.0
        } else {
            130.0
        };
        node.left = px(screen.x - half_width);
        node.top = px(screen.y - 10.0);
    }
}

fn animate_loot(
    time: Res<Time>,
    mut bobs: Query<(&LootBob, &mut Transform), Without<LootSpin>>,
    mut spins: Query<&mut Transform, (With<LootSpin>, Without<LootBob>)>,
) {
    let t = time.elapsed_secs();
    for (bob, mut transform) in &mut bobs {
        transform.translation.y = bob.base + (t * 2.2 + bob.phase).sin() * 0.14;
    }
    for mut transform in &mut spins {
        transform.rotation = Quat::from_rotation_y(t * 1.8) * Quat::from_rotation_x(0.78);
    }
}

#[allow(clippy::too_many_arguments)]
fn bind_animation_player(
    scene_ready: On<WorldInstanceReady>,
    scenes: Query<&HeroScene>,
    mut commands: Commands,
    animations: Res<KnightAnimations>,
    visuals: Res<VisualAssets>,
    children: Query<&Children>,
    mut players: Query<&mut AnimationPlayer>,
    mut materials: Query<&mut MeshMaterial3d<StandardMaterial>>,
) {
    let Ok(scene) = scenes.get(scene_ready.entity) else {
        return;
    };
    for descendant in children.iter_descendants(scene_ready.entity) {
        if scene.kind == VisualKind::Mob
            && let Ok(mut material) = materials.get_mut(descendant)
        {
            material.0 = visuals.ghost_material.clone();
        }
        if let Ok(mut player) = players.get_mut(descendant) {
            let mut transitions = AnimationTransitions::new();
            transitions
                .play(&mut player, animations.idle, Duration::ZERO)
                .set_repeat(RepeatAnimation::Forever);
            commands.entity(descendant).insert((
                AnimationGraphHandle(animations.graph.clone()),
                transitions,
                BoundAnimation {
                    owner: scene.owner,
                    kind: scene.kind,
                    action_seq: u32::MAX,
                    current: AnimId::Idle,
                    one_shot: false,
                    dead: false,
                },
            ));
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_characters(
    animations: Res<KnightAnimations>,
    mut bound: Query<(
        &mut AnimationPlayer,
        &mut AnimationTransitions,
        &mut BoundAnimation,
    )>,
    players: Query<(&PlayerAction, &PlayerVitals)>,
    mobs: Query<&MobHealth>,
    roots: Query<&VisualRoot>,
) {
    for (mut player, mut transitions, mut state) in &mut bound {
        let Ok(root) = roots.get(state.owner) else {
            continue;
        };
        let mut requested: Option<(AnimId, bool)> = None;
        if state.kind == VisualKind::Player {
            let Ok((action, vitals)) = players.get(state.owner) else {
                continue;
            };
            if action.kind != ActionKind::None && action.seq != state.action_seq {
                state.action_seq = action.seq;
                let id = AnimId::from(action.kind);
                requested = Some((id, true));
            } else if !vitals.alive && state.current != AnimId::Die {
                requested = Some((AnimId::Die, true));
            } else if vitals.alive && state.current == AnimId::Die {
                requested = Some((AnimId::Idle, false));
            }
        } else if let Ok(health) = mobs.get(state.owner) {
            if !health.alive && !state.dead {
                state.dead = true;
                requested = Some((AnimId::Die, true));
            } else if health.alive && state.dead {
                state.dead = false;
                requested = Some((AnimId::Idle, false));
            }
        }

        if let Some((id, one_shot)) = requested
            && let Some(index) = id.index(&animations)
        {
            let active = transitions.play(&mut player, index, Duration::from_millis(80));
            if one_shot {
                active.set_repeat(RepeatAnimation::Never);
            } else {
                active.set_repeat(RepeatAnimation::Forever).replay();
            }
            state.current = id;
            state.one_shot = one_shot;
        }

        if state.one_shot {
            let finished = state.current.index(&animations).is_none_or(|index| {
                player
                    .animation(index)
                    .is_none_or(|active| active.is_finished())
            });
            if finished {
                if state.kind == VisualKind::Player {
                    let dead = players
                        .get(state.owner)
                        .is_ok_and(|(_, vitals)| !vitals.alive);
                    if dead {
                        state.current = AnimId::Die;
                    } else {
                        state.one_shot = false;
                    }
                } else if state.dead {
                    state.current = AnimId::Die;
                } else {
                    state.one_shot = false;
                }
            }
        }

        if !state.one_shot && !state.dead && state.current != AnimId::Die {
            let desired = if root.speed > 5.3 {
                AnimId::Run
            } else if root.speed > 0.25 {
                AnimId::Walk
            } else {
                AnimId::Idle
            };
            if desired != state.current
                && let Some(index) = desired.index(&animations)
            {
                transitions
                    .play(&mut player, index, Duration::from_millis(180))
                    .set_repeat(RepeatAnimation::Forever)
                    .replay();
                state.current = desired;
            }
        }
    }
}

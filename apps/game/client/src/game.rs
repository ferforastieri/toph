use std::collections::{HashMap, HashSet};
use std::f32::consts::PI;
use std::time::Duration;

use bevy::animation::prelude::*;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::light::CascadeShadowConfigBuilder;
use bevy::math::Affine2;
use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;
use serde_json::{Value, json};

use crate::boot::{Boot, parse_layout};
use crate::dom;
use crate::net::{self, NetInbox};

const LAYOUT: &str = include_str!("../assets/solmar/layout.txt");
const CHARACTERS: [(&str, &str); 9] = [
    ("warrior", "Warrior.glb"),
    ("guardian", "Monk.glb"),
    ("thief", "Rogue.glb"),
    ("priest", "Cleric.glb"),
    ("wizard", "Wizard.glb"),
    ("archer", "Ranger.glb"),
    ("idoll", "Ranger.glb"),
    ("magician", "Wizard.glb"),
    ("soldier", "Warrior.glb"),
];

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CharAssets>()
            .init_resource::<ActorMap>()
            .init_resource::<Net>()
            .init_resource::<CameraRig>()
            .init_resource::<Session>()
            .add_systems(
                Startup,
                (setup_scene, setup_characters, start_network).chain(),
            )
            .add_systems(
                Update,
                (
                    camera_control,
                    handle_input,
                    poll_network,
                    update_actors,
                    update_animations,
                    connection_watchdog,
                )
                    .chain(),
            );
    }
}

fn appearance(archetype: &str) -> (&'static str, f32) {
    let glb = CHARACTERS
        .iter()
        .find(|(id, _)| *id == archetype)
        .map(|(_, file)| *file)
        .unwrap_or("Warrior.glb");
    (glb, 0.82)
}

#[derive(Resource, Default)]
struct CharAssets {
    graphs: HashMap<String, CharGraph>,
}

#[derive(Clone)]
struct CharGraph {
    graph: Handle<AnimationGraph>,
    idle: AnimationNodeIndex,
    walk: AnimationNodeIndex,
}

#[derive(Resource, Default)]
struct ActorMap(HashMap<String, Entity>);

#[derive(Resource, Default)]
struct Net(NetInbox);

#[derive(Resource)]
struct CameraRig {
    yaw: f32,
    pitch: f32,
    distance: f32,
}

impl Default for CameraRig {
    fn default() -> Self {
        Self {
            yaw: 0.0,
            pitch: 0.40,
            distance: 11.5,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ConnState {
    Connecting,
    AwaitingWorld,
    Entered,
    Failed,
}

#[derive(Resource)]
struct Session {
    state: ConnState,
    elapsed: f32,
    last_rx: f32,
    ping_timer: f32,
    hud_timer: f32,
    authenticate_sent: bool,
    last_move: (f32, f32),
    last_move_at: f32,
    connected_label: String,
    travelers_label: String,
}

impl Default for Session {
    fn default() -> Self {
        Self {
            state: ConnState::Connecting,
            elapsed: 0.0,
            last_rx: 0.0,
            ping_timer: 0.0,
            hud_timer: 0.0,
            authenticate_sent: false,
            last_move: (0.0, 0.0),
            last_move_at: 0.0,
            connected_label: "Conectado".to_string(),
            travelers_label: "viajantes".to_string(),
        }
    }
}

#[derive(Component)]
struct Actor {
    archetype: String,
    target: Vec3,
    is_local: bool,
    moving: bool,
    face_yaw: f32,
    snap: bool,
}

#[derive(Component)]
struct CharacterGraph {
    archetype: String,
}

#[derive(Component)]
struct ActorAnim {
    root: Entity,
}

#[derive(Component)]
struct ClipState {
    idle: AnimationNodeIndex,
    walk: AnimationNodeIndex,
    walking: bool,
}

// ---------------------------------------------------------------------------
// Scene and characters
// ---------------------------------------------------------------------------

fn setup_scene(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let water = materials.add(StandardMaterial {
        base_color: Color::srgb(0.06, 0.29, 0.35),
        perceptual_roughness: 0.28,
        metallic: 0.1,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(1400.0, 1400.0))),
        MeshMaterial3d(water),
        Transform::from_xyz(0.0, -0.65, 0.0),
    ));

    let paving = materials.add(StandardMaterial {
        base_color_texture: Some(asset_server.load("solmar/paving.jpg")),
        uv_transform: Affine2::from_scale(Vec2::splat(28.0)),
        perceptual_roughness: 0.92,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(144.0, 0.8, 160.0))),
        MeshMaterial3d(paving),
        Transform::from_xyz(0.0, -0.4, -12.0),
    ));

    for module in parse_layout(LAYOUT) {
        let root = Vec3::new(module.x, 0.0, module.z);
        let rotation = Quat::from_rotation_y(module.yaw_deg.to_radians());
        match module.model.as_str() {
            "mare" | "coral" | "noite" | "mel" => {
                spawn_house(&mut commands, &asset_server, &module.model, root, rotation);
            }
            other => {
                spawn_scene(
                    &mut commands,
                    &asset_server,
                    &format!("solmar/{other}.glb"),
                    Transform::from_translation(root).with_rotation(rotation),
                );
            }
        }
    }

    commands.spawn((
        DirectionalLight {
            illuminance: 11_000.0,
            color: Color::srgb(1.0, 0.94, 0.82),
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.78, 0.48, 0.0)),
        CascadeShadowConfigBuilder {
            first_cascade_far_bound: 36.0,
            maximum_distance: 110.0,
            ..default()
        }
        .build(),
    ));

    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 7.5, 6.0).looking_at(Vec3::new(0.0, 1.5, -8.0), Vec3::Y),
    ));
}

fn spawn_scene(
    commands: &mut Commands,
    asset_server: &AssetServer,
    asset: &str,
    transform: Transform,
) {
    commands.spawn((
        WorldAssetRoot(asset_server.load(format!("{asset}#Scene0"))),
        transform,
    ));
}

fn spawn_house(
    commands: &mut Commands,
    asset_server: &AssetServer,
    model: &str,
    root: Vec3,
    rotation: Quat,
) {
    let (altura, roof, awning) = match model {
        "mare" => (6.25_f32, "telhado_jade", "toldo_jade"),
        "coral" => (6.7, "telhado_cobre", "toldo_cobre"),
        "noite" => (6.1, "telhado_anil", "toldo_jade"),
        _ => (6.45, "telhado_mel", "toldo_cobre"),
    };
    let place = |local: Vec3, local_yaw_deg: f32| -> Transform {
        Transform::from_translation(root + rotation * local)
            .with_rotation(rotation * Quat::from_rotation_y(local_yaw_deg.to_radians()))
    };
    spawn_scene(
        commands,
        asset_server,
        &format!("solmar/{model}.glb"),
        Transform::from_translation(root).with_rotation(rotation),
    );
    spawn_scene(
        commands,
        asset_server,
        &format!("solmar/{roof}.glb"),
        place(Vec3::new(0.0, altura, 0.0), 0.0),
    );
    spawn_scene(
        commands,
        asset_server,
        "solmar/chamine.glb",
        place(
            Vec3::new(if root.x > 0.0 { 2.0 } else { -2.0 }, altura, -1.5),
            0.0,
        ),
    );
    spawn_scene(
        commands,
        asset_server,
        "solmar/portal.glb",
        place(Vec3::new(0.0, 0.02, 3.62), 35.0),
    );
    if model != "mel" {
        spawn_scene(
            commands,
            asset_server,
            "solmar/sacada.glb",
            place(Vec3::new(0.0, 3.45, 3.59), 55.0),
        );
    }
    for side in [-1.0_f32, 1.0] {
        spawn_scene(
            commands,
            asset_server,
            &format!("solmar/{awning}.glb"),
            place(Vec3::new(side * 2.64, 2.42, 3.62), 0.0),
        );
    }
}

fn setup_characters(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut char_assets: ResMut<CharAssets>,
    mut actor_map: ResMut<ActorMap>,
    boot: Res<Boot>,
    mut session: ResMut<Session>,
) {
    let mut glb_graphs: HashMap<
        &'static str,
        (
            Handle<AnimationGraph>,
            AnimationNodeIndex,
            AnimationNodeIndex,
        ),
    > = HashMap::new();
    for (_, glb) in CHARACTERS {
        if glb_graphs.contains_key(glb) {
            continue;
        }
        let idle =
            asset_server.load(GltfAssetLabel::Animation(0).from_asset(format!("characters/{glb}")));
        let walk =
            asset_server.load(GltfAssetLabel::Animation(2).from_asset(format!("characters/{glb}")));
        let (graph, indices) = AnimationGraph::from_clips([idle, walk]);
        let handle = graphs.add(graph);
        glb_graphs.insert(glb, (handle, indices[0], indices[1]));
    }
    for (archetype, glb) in CHARACTERS {
        let entry = &glb_graphs[glb];
        char_assets.graphs.insert(
            archetype.to_string(),
            CharGraph {
                graph: entry.0.clone(),
                idle: entry.1,
                walk: entry.2,
            },
        );
    }

    let start = Vec3::new(0.0, 0.0, -8.0);
    let entity = spawn_character(
        &mut commands,
        &asset_server,
        &boot.character.archetype,
        start,
        true,
    );
    actor_map.0.insert(boot.character.id.clone(), entity);

    match boot.locale.as_str() {
        "en" => {
            session.connected_label = "Connected".to_string();
            session.travelers_label = "travelers".to_string();
        }
        "es" => {
            session.connected_label = "Conectado".to_string();
            session.travelers_label = "viajeros".to_string();
        }
        _ => {
            session.connected_label = "Conectado".to_string();
            session.travelers_label = "viajantes".to_string();
        }
    }
}

fn start_network(mut net: ResMut<Net>, mut session: ResMut<Session>, boot: Res<Boot>) {
    let inbox = NetInbox::default();
    net.0 = inbox.clone();
    if net::connect(&boot.endpoint, &inbox).is_err() {
        fail(&mut session, &boot, "connect_failed");
    }
}

fn spawn_character(
    commands: &mut Commands,
    asset_server: &AssetServer,
    archetype: &str,
    position: Vec3,
    is_local: bool,
) -> Entity {
    let (glb, scale) = appearance(archetype);
    let mut entity = commands.spawn((
        Actor {
            archetype: archetype.to_string(),
            target: position,
            is_local,
            moving: false,
            face_yaw: PI,
            snap: true,
        },
        CharacterGraph {
            archetype: archetype.to_string(),
        },
        Transform::from_translation(position)
            .with_rotation(Quat::from_rotation_y(PI))
            .with_scale(Vec3::splat(scale)),
        WorldAssetRoot(asset_server.load(format!("characters/{glb}#Scene0"))),
    ));
    entity.observe(play_idle_when_ready);
    entity.id()
}

fn play_idle_when_ready(
    scene_ready: On<WorldInstanceReady>,
    mut commands: Commands,
    children: Query<&Children>,
    roots: Query<&CharacterGraph>,
    assets: Res<CharAssets>,
    mut players: Query<(Entity, &mut AnimationPlayer)>,
) {
    let Ok(marker) = roots.get(scene_ready.entity) else {
        return;
    };
    let Some(graph) = assets.graphs.get(&marker.archetype) else {
        return;
    };
    for child in children.iter_descendants(scene_ready.entity) {
        if let Ok((entity, mut player)) = players.get_mut(child) {
            let mut transitions = AnimationTransitions::new();
            transitions
                .play(&mut player, graph.idle, Duration::ZERO)
                .repeat();
            commands
                .entity(entity)
                .insert(AnimationGraphHandle(graph.graph.clone()))
                .insert(transitions)
                .insert(ClipState {
                    idle: graph.idle,
                    walk: graph.walk,
                    walking: false,
                })
                .insert(ActorAnim {
                    root: scene_ready.entity,
                });
        }
    }
}

// ---------------------------------------------------------------------------
// Camera, input and animations
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
fn camera_control(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    mut rig: ResMut<CameraRig>,
    actors: Query<(&Actor, &Transform), Without<Camera3d>>,
    mut cameras: Query<&mut Transform, With<Camera3d>>,
) {
    let dt = time.delta_secs();
    if keys.pressed(KeyCode::KeyQ) {
        rig.yaw += 1.6 * dt;
    }
    if keys.pressed(KeyCode::KeyE) {
        rig.yaw -= 1.6 * dt;
    }
    if buttons.pressed(MouseButton::Left) {
        rig.yaw -= motion.delta.x * 0.004;
        rig.pitch = (rig.pitch + motion.delta.y * 0.003).clamp(0.08, 1.15);
    }
    if scroll.delta.y.abs() > 0.01 {
        rig.distance = (rig.distance - scroll.delta.y * 0.8).clamp(5.0, 26.0);
    }
    let focus = actors
        .iter()
        .find(|(actor, _)| actor.is_local)
        .map(|(_, transform)| transform.translation)
        .unwrap_or(Vec3::new(0.0, 0.0, -8.0));
    let target = Vec3::new(focus.x, 1.6, focus.z);
    let offset = Vec3::new(
        rig.yaw.sin() * rig.pitch.cos(),
        rig.pitch.sin(),
        rig.yaw.cos() * rig.pitch.cos(),
    ) * rig.distance;
    for mut transform in &mut cameras {
        transform.translation = target + offset;
        transform.look_at(target, Vec3::Y);
    }
}

fn handle_input(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    rig: Res<CameraRig>,
    boot: Res<Boot>,
    mut session: ResMut<Session>,
    mut actors: Query<&mut Actor>,
) {
    if session.state != ConnState::Entered {
        return;
    }
    let Some(mut local) = actors.iter_mut().find(|actor| actor.is_local) else {
        return;
    };
    let forward_amount = (keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp)) as i32
        as f32
        - (keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown)) as i32 as f32;
    let right_amount = (keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight)) as i32
        as f32
        - (keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft)) as i32 as f32;
    let forward = Vec2::new(-rig.yaw.sin(), -rig.yaw.cos());
    let right = Vec2::new(rig.yaw.cos(), -rig.yaw.sin());
    let mut direction = forward * forward_amount + right * right_amount;
    if direction.length_squared() > 0.0001 {
        direction = direction.normalize();
    } else {
        direction = Vec2::ZERO;
    }
    local.moving = direction != Vec2::ZERO;
    if local.moving {
        local.face_yaw = (-direction.x).atan2(-direction.y);
    }
    let now = time.elapsed_secs();
    let changed = (direction.x - session.last_move.0).abs() > 0.001
        || (direction.y - session.last_move.1).abs() > 0.001;
    if changed && now - session.last_move_at >= 0.05 {
        if net::send_json(&json!({ "type": "move", "dx": direction.x, "dy": direction.y })).is_ok()
        {
            session.last_move = (direction.x, direction.y);
            session.last_move_at = now;
        } else {
            fail(&mut session, &boot, "send_failed");
        }
    }
}

fn update_actors(time: Res<Time>, mut query: Query<(&mut Actor, &mut Transform)>) {
    let dt = time.delta_secs().min(0.1);
    let blend = 1.0 - (-10.0 * dt).exp();
    let rot_blend = 1.0 - (-10.0 * dt).exp();
    for (mut actor, mut transform) in &mut query {
        if actor.snap {
            transform.translation = actor.target;
            actor.snap = false;
        } else {
            transform.translation = transform.translation.lerp(actor.target, blend);
        }
        if actor.is_local && actor.moving {
            transform.rotation = transform
                .rotation
                .slerp(Quat::from_rotation_y(actor.face_yaw), rot_blend);
        }
        let (_, scale) = appearance(&actor.archetype);
        transform.scale = Vec3::splat(scale);
    }
}

fn update_animations(
    actors: Query<&Actor>,
    mut players: Query<(
        &mut AnimationPlayer,
        &mut AnimationTransitions,
        &mut ClipState,
        &ActorAnim,
    )>,
) {
    for (mut player, mut transitions, mut clip, link) in &mut players {
        let Ok(actor) = actors.get(link.root) else {
            continue;
        };
        if actor.moving != clip.walking {
            clip.walking = actor.moving;
            let index = if clip.walking { clip.walk } else { clip.idle };
            transitions
                .play(&mut player, index, Duration::from_millis(170))
                .repeat();
        }
    }
}

// ---------------------------------------------------------------------------
// Network protocol
// ---------------------------------------------------------------------------

fn fail(session: &mut Session, boot: &Boot, detail: &str) {
    if session.state == ConnState::Failed {
        return;
    }
    session.state = ConnState::Failed;
    net::close();
    dom::show_error(&format!("{} ({detail})", boot.labels.error));
}

#[allow(clippy::too_many_arguments)]
fn poll_network(
    mut commands: Commands,
    time: Res<Time>,
    boot: Res<Boot>,
    mut session: ResMut<Session>,
    net: Res<Net>,
    char_assets: Res<CharAssets>,
    asset_server: Res<AssetServer>,
    mut actor_map: ResMut<ActorMap>,
    mut actors: Query<&mut Actor>,
) {
    let dt = time.delta_secs();
    session.hud_timer += dt;
    if session.state == ConnState::Failed {
        let _ = net.0.drain();
        return;
    }
    for raw in net.0.drain() {
        let Ok(message) = serde_json::from_str::<Value>(&raw) else {
            continue;
        };
        if let Some(event) = message.get("__event").and_then(|value| value.as_str()) {
            match event {
                "open" => {
                    if !session.authenticate_sent {
                        session.authenticate_sent = true;
                        session.elapsed = 0.0;
                        if net::send_json(&json!({ "type": "authenticate", "ticket": boot.ticket }))
                            .is_err()
                        {
                            fail(&mut session, &boot, "send_failed");
                            return;
                        }
                    }
                }
                "error" => {
                    fail(&mut session, &boot, "socket_error");
                    return;
                }
                "close" => {
                    fail(&mut session, &boot, "socket_closed");
                    return;
                }
                _ => {}
            }
            continue;
        }
        let kind = message
            .get("type")
            .and_then(|value| value.as_str())
            .unwrap_or("");
        match kind {
            "authenticated" => {
                let owns_character = message
                    .get("characters")
                    .and_then(|value| value.as_array())
                    .is_some_and(|characters| {
                        characters.iter().any(|item| {
                            item.get("id").and_then(|value| value.as_str())
                                == Some(boot.character.id.as_str())
                        })
                    });
                if !owns_character {
                    fail(&mut session, &boot, "character_not_found");
                    return;
                }
                session.state = ConnState::AwaitingWorld;
                session.elapsed = 0.0;
                if net::send_json(
                    &json!({ "type": "enter_world", "characterId": boot.character.id }),
                )
                .is_err()
                {
                    fail(&mut session, &boot, "send_failed");
                    return;
                }
            }
            "entered_world" => {
                let matches_character = message.get("characterId").and_then(|value| value.as_str())
                    == Some(boot.character.id.as_str());
                let matches_world =
                    message.get("worldId").and_then(|value| value.as_str()) == Some("solmar");
                if !matches_character || !matches_world {
                    fail(&mut session, &boot, "unexpected_world");
                    return;
                }
                session.state = ConnState::Entered;
                session.elapsed = 0.0;
                session.last_rx = 0.0;
                session.ping_timer = 0.0;
                session.hud_timer = 1.0;
                let position = message
                    .get("position")
                    .map(|value| {
                        (
                            value.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                            value.get("y").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                        )
                    })
                    .unwrap_or((0.0, 0.0));
                sync_players(
                    &mut commands,
                    &asset_server,
                    &char_assets,
                    &boot,
                    &mut actor_map,
                    &mut actors,
                    message.get("players"),
                    Some(position),
                );
                let status = format!("{} · {}", session.connected_label, boot.server_name);
                let pos_label = format!("X: {:.0} · Y: {:.0}", position.0, position.1);
                dom::show_ready(&status, &pos_label);
                session.last_move = (0.0, 0.0);
            }
            "snapshot" => {
                session.last_rx = 0.0;
                let players = message.get("players");
                sync_players(
                    &mut commands,
                    &asset_server,
                    &char_assets,
                    &boot,
                    &mut actor_map,
                    &mut actors,
                    players,
                    None,
                );
                if session.hud_timer >= 0.2 {
                    session.hud_timer = 0.0;
                    let count = players
                        .and_then(|value| value.as_array())
                        .map(|items| items.len())
                        .unwrap_or(1);
                    let local_pos = players
                        .and_then(|value| value.as_array())
                        .and_then(|items| {
                            items.iter().find(|item| {
                                item.get("characterId").and_then(|v| v.as_str())
                                    == Some(boot.character.id.as_str())
                            })
                        })
                        .map(|item| {
                            (
                                item.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0),
                                item.get("y").and_then(|v| v.as_f64()).unwrap_or(0.0),
                            )
                        });
                    if let Some((x, y)) = local_pos {
                        let status = format!(
                            "{} · {} {}",
                            session.connected_label, count, session.travelers_label
                        );
                        let pos_label = format!("X: {x:.0} · Y: {y:.0}");
                        dom::set_hud(&status, &pos_label);
                    }
                }
            }
            "pong" => {}
            "error" => {
                let code = message
                    .get("code")
                    .and_then(|value| value.as_str())
                    .unwrap_or("server_error");
                fail(&mut session, &boot, code);
                return;
            }
            _ => {}
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn sync_players(
    commands: &mut Commands,
    asset_server: &AssetServer,
    char_assets: &CharAssets,
    boot: &Boot,
    actor_map: &mut ActorMap,
    actors: &mut Query<&mut Actor>,
    players: Option<&Value>,
    local_position: Option<(f32, f32)>,
) {
    let Some(items) = players.and_then(|value| value.as_array()) else {
        if let Some((x, y)) = local_position
            && let Some(entity) = actor_map.0.get(&boot.character.id).copied()
            && let Ok(mut actor) = actors.get_mut(entity)
        {
            actor.target = Vec3::new(x, 0.0, y);
            actor.snap = true;
        }
        return;
    };
    let mut seen = HashSet::new();
    for item in items {
        let Some(id) = item.get("characterId").and_then(|value| value.as_str()) else {
            continue;
        };
        let x = item
            .get("x")
            .and_then(|value| value.as_f64())
            .unwrap_or(0.0) as f32;
        let y = item
            .get("y")
            .and_then(|value| value.as_f64())
            .unwrap_or(0.0) as f32;
        let archetype = item
            .get("archetype")
            .and_then(|value| value.as_str())
            .unwrap_or("warrior");
        let target = Vec3::new(x, 0.0, y);
        seen.insert(id.to_string());
        if let Some(entity) = actor_map.0.get(id).copied() {
            if let Ok(mut actor) = actors.get_mut(entity) {
                let moved = actor.target.distance(target) > 0.02;
                actor.target = target;
                if id == boot.character.id {
                    if let Some((px, py)) = local_position {
                        actor.target = Vec3::new(px, 0.0, py);
                        actor.snap = true;
                    }
                } else {
                    actor.moving = moved;
                }
            }
        } else if id != boot.character.id {
            let archetype = if char_assets.graphs.contains_key(archetype) {
                archetype
            } else {
                "warrior"
            };
            let entity = spawn_character(commands, asset_server, archetype, target, false);
            actor_map.0.insert(id.to_string(), entity);
        }
    }
    let stale: Vec<String> = actor_map
        .0
        .keys()
        .filter(|id| *id != &boot.character.id && !seen.contains(*id))
        .cloned()
        .collect();
    for id in stale {
        if let Some(entity) = actor_map.0.remove(&id) {
            commands.entity(entity).despawn();
        }
    }
}

fn connection_watchdog(time: Res<Time>, boot: Res<Boot>, mut session: ResMut<Session>) {
    if session.state == ConnState::Failed {
        return;
    }
    let dt = time.delta_secs();
    session.elapsed += dt;
    session.last_rx += dt;
    session.ping_timer += dt;
    if session.state == ConnState::Entered {
        if session.last_rx > 65.0 {
            fail(&mut session, &boot, "timeout");
            return;
        }
        if session.ping_timer >= 15.0 {
            if net::send_json(&json!({ "type": "ping" })).is_err() {
                fail(&mut session, &boot, "send_failed");
            }
            session.ping_timer = 0.0;
        }
    } else if session.elapsed > 15.0 {
        fail(&mut session, &boot, "timeout");
    }
}

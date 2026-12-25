mod props;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::Indices;
use bevy::prelude::*;
use bevy::render::render_resource::PrimitiveTopology;
use toph_game_core::{CameraOrbit, Controlled, GameWorldMap, Position, ground_height, smoothstep};

pub use props::Spawner;

#[derive(Clone, Resource)]
pub struct WorldAssets {
    pub cube: Handle<Mesh>,
    pub cylinder: Handle<Mesh>,
    pub sphere: Handle<Mesh>,
    pub ico: Handle<Mesh>,
    pub cone: Handle<Mesh>,
    pub stone: Handle<StandardMaterial>,
    pub stone_dark: Handle<StandardMaterial>,
    pub stone_light: Handle<StandardMaterial>,
    pub wood: Handle<StandardMaterial>,
    pub wood_dark: Handle<StandardMaterial>,
    pub roof_gold: Handle<StandardMaterial>,
    pub roof_jade: Handle<StandardMaterial>,
    pub cloth_jade: Handle<StandardMaterial>,
    pub cloth_parchment: Handle<StandardMaterial>,
    pub gold: Handle<StandardMaterial>,
    pub crimson: Handle<StandardMaterial>,
    pub crystal: Handle<StandardMaterial>,
    pub glow: Handle<StandardMaterial>,
    pub water_glow: Handle<StandardMaterial>,
    pub foliage_dark: Handle<StandardMaterial>,
    pub foliage_mid: Handle<StandardMaterial>,
    pub foliage_light: Handle<StandardMaterial>,
    pub trunk: Handle<StandardMaterial>,
    pub blossom: Handle<StandardMaterial>,
    pub rock: Handle<StandardMaterial>,
}

#[derive(Resource)]
struct CameraRig {
    focus: Vec3,
}

pub struct GameWorldPlugin;

impl Plugin for GameWorldPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_world)
            .add_systems(Update, update_camera);
    }
}

fn setup_world(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    world: Res<GameWorldMap>,
) {
    let assets = build_assets(&mut meshes, &mut materials);

    // Terrain mesh driven by the shared deterministic height function.
    commands.spawn((
        Mesh3d(build_terrain(&mut meshes)),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::WHITE,
            perceptual_roughness: 0.96,
            metallic: 0.0,
            ..default()
        })),
        Transform::default(),
    ));

    spawn_plaza(&mut commands, &mut meshes, &assets);
    spawn_props(&mut commands, &assets, &world.0);

    let spawn = world.0.spawn();
    let spawn_focus = Vec3::new(spawn.x, ground_height(spawn.x, spawn.z) + 1.15, spawn.z);
    commands.spawn((
        Camera3d::default(),
        Msaa::Off,
        Projection::Perspective(PerspectiveProjection {
            fov: 58f32.to_radians(),
            near: 0.1,
            far: 320.0,
            ..default()
        }),
        Transform::from_xyz(spawn.x, spawn_focus.y + 5.5, spawn.z + 9.5)
            .looking_at(spawn_focus, Vec3::Y),
        DistanceFog {
            color: Color::srgb(0.36, 0.58, 0.68),
            falloff: FogFalloff::Linear {
                start: 46.0,
                end: 112.0,
            },
            ..default()
        },
    ));
    commands.insert_resource(CameraRig { focus: spawn_focus });
    commands.insert_resource(assets);
}

fn build_assets(
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> WorldAssets {
    let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let cylinder = meshes.add(Cylinder::new(0.5, 1.0));
    let sphere = meshes.add(Sphere::new(1.0).mesh().uv(18, 12));
    let ico = meshes.add(Sphere::new(1.0).mesh().ico(1).unwrap());
    let cone = meshes.add(Cone::new(0.5, 1.0));

    let mat =
        |materials: &mut Assets<StandardMaterial>, color: Color, roughness: f32, metallic: f32| {
            materials.add(StandardMaterial {
                base_color: color,
                perceptual_roughness: roughness,
                metallic,
                ..default()
            })
        };
    let emissive = |materials: &mut Assets<StandardMaterial>, color: Color, emissive: [f32; 3]| {
        materials.add(StandardMaterial {
            base_color: color,
            emissive: LinearRgba::new(emissive[0], emissive[1], emissive[2], 1.0),
            perceptual_roughness: 0.35,
            ..default()
        })
    };

    WorldAssets {
        cube,
        cylinder,
        sphere,
        ico,
        cone,
        stone: mat(materials, Color::srgb(0.70, 0.64, 0.53), 0.9, 0.0),
        stone_dark: mat(materials, Color::srgb(0.38, 0.40, 0.39), 0.92, 0.0),
        stone_light: mat(materials, Color::srgb(0.83, 0.78, 0.67), 0.88, 0.0),
        wood: mat(materials, Color::srgb(0.46, 0.30, 0.18), 0.85, 0.0),
        wood_dark: mat(materials, Color::srgb(0.25, 0.16, 0.10), 0.9, 0.0),
        roof_gold: mat(materials, Color::srgb(0.87, 0.61, 0.25), 0.65, 0.1),
        roof_jade: mat(materials, Color::srgb(0.10, 0.45, 0.39), 0.6, 0.1),
        cloth_jade: mat(materials, Color::srgb(0.08, 0.48, 0.39), 0.92, 0.0),
        cloth_parchment: mat(materials, Color::srgb(0.93, 0.87, 0.72), 0.92, 0.0),
        gold: mat(materials, Color::srgb(0.96, 0.74, 0.34), 0.38, 0.55),
        crimson: mat(materials, Color::srgb(0.72, 0.18, 0.18), 0.8, 0.0),
        crystal: emissive(materials, Color::srgb(0.32, 0.85, 0.90), [0.12, 0.62, 0.72]),
        glow: emissive(materials, Color::srgb(1.0, 0.82, 0.48), [2.2, 1.35, 0.52]),
        water_glow: emissive(materials, Color::srgb(0.10, 0.58, 0.62), [0.05, 0.32, 0.38]),
        foliage_dark: mat(materials, Color::srgb(0.06, 0.30, 0.20), 0.95, 0.0),
        foliage_mid: mat(materials, Color::srgb(0.12, 0.43, 0.25), 0.95, 0.0),
        foliage_light: mat(materials, Color::srgb(0.23, 0.56, 0.30), 0.95, 0.0),
        trunk: mat(materials, Color::srgb(0.34, 0.22, 0.14), 0.95, 0.0),
        blossom: mat(materials, Color::srgb(0.95, 0.62, 0.70), 0.9, 0.0),
        rock: mat(materials, Color::srgb(0.48, 0.50, 0.49), 0.92, 0.0),
    }
}

fn spawn_plaza(commands: &mut Commands, meshes: &mut Assets<Mesh>, assets: &WorldAssets) {
    commands.spawn((
        Mesh3d(assets.cylinder.clone()),
        MeshMaterial3d(assets.stone.clone()),
        Transform::from_xyz(0.0, 0.026, 0.0).with_scale(Vec3::new(28.6, 0.02, 28.6)),
    ));
    // Central medallion and inlaid rings.
    commands.spawn((
        Mesh3d(assets.cylinder.clone()),
        MeshMaterial3d(assets.roof_jade.clone()),
        Transform::from_xyz(0.0, 0.042, 0.0).with_scale(Vec3::new(5.6, 0.012, 5.6)),
    ));
    commands.spawn((
        Mesh3d(assets.cylinder.clone()),
        MeshMaterial3d(assets.stone_light.clone()),
        Transform::from_xyz(0.0, 0.05, 0.0).with_scale(Vec3::new(4.4, 0.012, 4.4)),
    ));
    for (inner, outer, material) in [
        (4.7, 4.8, &assets.gold),
        (9.7, 9.82, &assets.roof_jade),
        (13.6, 13.74, &assets.gold),
    ] {
        commands.spawn((
            Mesh3d(meshes.add(Torus::new(inner, outer))),
            MeshMaterial3d(material.clone()),
            Transform::from_xyz(0.0, 0.045, 0.0),
        ));
    }
    // Inlaid radial rays in the outer band, built from thin cuboids.
    for i in 0..8 {
        let angle = i as f32 * std::f32::consts::FRAC_PI_4;
        let radius = 11.7;
        commands.spawn((
            Mesh3d(assets.cube.clone()),
            MeshMaterial3d(assets.gold.clone()),
            Transform::from_xyz(angle.sin() * radius, 0.04, angle.cos() * radius)
                .with_rotation(Quat::from_rotation_y(angle))
                .with_scale(Vec3::new(0.16, 0.012, 3.4)),
        ));
    }
}

fn spawn_props(commands: &mut Commands, assets: &WorldAssets, world: &toph_game_core::WorldMap) {
    for (index, prop) in world.props.iter().enumerate() {
        let y = ground_height(prop.x, prop.z);
        let transform = Transform::from_xyz(prop.x, y, prop.z)
            .with_rotation(Quat::from_rotation_y(prop.yaw))
            .with_scale(Vec3::splat(prop.scale));
        commands
            .spawn((transform, Visibility::default()))
            .with_children(|parent| {
                props::spawn_prop(parent, assets, &prop.kind, index as u32);
            });
    }
}

fn terrain_color(x: f32, z: f32, height: f32) -> [f32; 4] {
    let radius = (x * x + z * z).sqrt();
    let noise = ((x * 0.23).sin() * (z * 0.19).cos() + 1.0) * 0.5;
    let grass_dark = Color::srgb(0.10, 0.34, 0.20);
    let grass_light = Color::srgb(0.24, 0.52, 0.28);
    let grass = grass_dark.mix(
        &grass_light,
        (noise * 0.7 + (height + 0.4) * 0.25).clamp(0.0, 1.0),
    );
    let sand = Color::srgb(0.74, 0.64, 0.44);
    let shore = smoothstep(37.2, 40.8, radius);
    let land = grass.mix(&sand, shore);
    let water_depth = smoothstep(40.2, 45.0, radius);
    let seabed = Color::srgb(0.05, 0.22, 0.25);
    let color = land.mix(&seabed, water_depth);
    let linear = LinearRgba::from(color);
    [linear.red, linear.green, linear.blue, 1.0]
}

fn build_terrain(meshes: &mut Assets<Mesh>) -> Handle<Mesh> {
    const HALF: f32 = 46.0;
    const N: usize = 72;
    let step = (HALF * 2.0) / N as f32;
    let row = N + 1;
    let mut positions = Vec::with_capacity(row * row);
    let mut normals = Vec::with_capacity(row * row);
    let mut colors = Vec::with_capacity(row * row);
    let mut indices = Vec::with_capacity(N * N * 6);
    for iz in 0..=N {
        for ix in 0..=N {
            let x = -HALF + ix as f32 * step;
            let z = -HALF + iz as f32 * step;
            let h = ground_height(x, z);
            positions.push([x, h, z]);
            let eps = 0.6;
            let dx = (ground_height(x + eps, z) - ground_height(x - eps, z)) / (2.0 * eps);
            let dz = (ground_height(x, z + eps) - ground_height(x, z - eps)) / (2.0 * eps);
            let normal = Vec3::new(-dx, 1.0, -dz).normalize();
            normals.push([normal.x, normal.y, normal.z]);
            colors.push(terrain_color(x, z, h));
        }
    }
    for iz in 0..N {
        for ix in 0..N {
            let a = (iz * row + ix) as u32;
            let b = a + 1;
            let c = a + row as u32;
            let d = c + 1;
            indices.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }
    let mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices));
    meshes.add(mesh)
}

#[allow(clippy::too_many_arguments)]
fn update_camera(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut orbit: ResMut<CameraOrbit>,
    mut rig: ResMut<CameraRig>,
    mut camera: Query<&mut Transform, With<Camera3d>>,
    local: Query<&Position, With<Controlled>>,
    world: Res<GameWorldMap>,
) {
    let dt = time.delta_secs().min(0.1);
    if keys.pressed(KeyCode::KeyQ) {
        orbit.yaw += 1.7 * dt;
    }
    if keys.pressed(KeyCode::KeyE) {
        orbit.yaw -= 1.7 * dt;
    }
    if keys.just_pressed(KeyCode::KeyV) {
        orbit.first_person = !orbit.first_person;
    }
    if keys.pressed(KeyCode::Equal) || keys.pressed(KeyCode::NumpadAdd) {
        orbit.distance = (orbit.distance - 8.0 * dt).clamp(5.5, 15.5);
    }
    if keys.pressed(KeyCode::Minus) || keys.pressed(KeyCode::NumpadSubtract) {
        orbit.distance = (orbit.distance + 8.0 * dt).clamp(5.5, 15.5);
    }
    orbit.pitch = orbit.pitch.clamp(0.26, 1.05);

    let feet = local.single().map_or_else(
        |_| {
            let spawn = world.0.spawn();
            Vec3::new(spawn.x, ground_height(spawn.x, spawn.z), spawn.z)
        },
        |position| {
            Vec3::new(
                position.x,
                ground_height(position.x, position.z),
                position.z,
            )
        },
    );
    let target_focus = feet + Vec3::new(0.0, 1.25, 0.0);
    let blend = 1.0 - (-dt * 9.5).exp();
    rig.focus = rig.focus.lerp(target_focus, blend);

    let Ok(mut transform) = camera.single_mut() else {
        return;
    };
    if orbit.first_person {
        let eye = rig.focus + Vec3::new(0.0, 0.42, 0.0);
        let forward = Vec3::new(-orbit.yaw.sin(), -0.05, -orbit.yaw.cos());
        *transform = Transform::from_translation(eye).looking_at(eye + forward, Vec3::Y);
    } else {
        let horizontal = orbit.distance * orbit.pitch.cos();
        let offset = Vec3::new(
            orbit.yaw.sin() * horizontal,
            orbit.distance * orbit.pitch.sin() + 0.6,
            orbit.yaw.cos() * horizontal,
        );
        *transform = Transform::from_translation(rig.focus + offset)
            .looking_at(rig.focus + Vec3::new(0.0, 0.15, 0.0), Vec3::Y);
    }
}

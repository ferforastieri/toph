mod camera;
use camera::*;
mod terrain;
use terrain::*;
mod scene;
use scene::*;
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
            .add_systems(Update, (update_camera, stream_props).chain());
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
    let mut far = assets.clone();
    far.cylinder = meshes.add(Cylinder::new(0.5, 1.).mesh().resolution(8));
    far.cone = meshes.add(Cone::new(0.5, 1.).mesh().resolution(8));
    far.sphere = assets.ico.clone();
    commands.insert_resource(FarProps(far));
    commands.insert_resource(assets);
}

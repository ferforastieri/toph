mod resolution;
use bevy::prelude::*;
use toph_game_core::theme;
use toph_game_core::{GameSettings, Quality, WATER_LEVEL};

#[derive(Component)]
pub struct Sun;

#[derive(Component)]
struct Mote {
    phase: f32,
    radius: f32,
    height: f32,
    speed: f32,
    center: Vec2,
}

#[derive(Component)]
struct WaterSurface;

pub struct GameRenderPlugin;

impl Plugin for GameRenderPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<toph_game_core::FrameBudget>()
            .add_systems(Startup, resolution::setup)
            .add_systems(Update, resolution::adapt)
            .add_systems(
                Startup,
                (setup_environment, spawn_water, spawn_motes).chain(),
            )
            .add_systems(
                Update,
                (animate_motes, animate_water, apply_quality).chain(),
            );
    }
}

fn setup_environment(mut commands: Commands) {
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.62, 0.78, 0.92),
        brightness: 550.0,
        ..default()
    });
    commands.spawn((
        Sun,
        DirectionalLight {
            color: Color::srgb(1.0, 0.91, 0.76),
            illuminance: 9_500.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(26.0, 42.0, 18.0).looking_at(Vec3::new(0.0, 0.0, -4.0), Vec3::Y),
    ));
}

fn spawn_water(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let water_material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.04, 0.34, 0.40, 0.80),
        emissive: LinearRgba::new(0.0, 0.035, 0.045, 1.0),
        metallic: 0.35,
        perceptual_roughness: 0.08,
        reflectance: 0.85,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    commands.spawn((
        WaterSurface,
        Mesh3d(meshes.add(Plane3d::default().mesh().size(240.0, 240.0))),
        MeshMaterial3d(water_material),
        Transform::from_xyz(0.0, WATER_LEVEL, 0.0),
    ));

    // Pale shoreline bands give the island a soft tropical edge without a custom shader.
    for (radius, alpha) in [(41.0, 0.18), (43.5, 0.12), (46.5, 0.08)] {
        let ring_material = materials.add(StandardMaterial {
            base_color: Color::srgba(0.55, 0.88, 0.84, alpha),
            emissive: LinearRgba::new(0.03, 0.09, 0.08, 1.0),
            perceptual_roughness: 0.4,
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        });
        commands.spawn((
            Mesh3d(meshes.add(Torus::new(radius - 0.35, radius))),
            MeshMaterial3d(ring_material),
            Transform::from_xyz(0.0, WATER_LEVEL + 0.02, 0.0),
        ));
    }
}

fn spawn_motes(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mesh = meshes.add(Sphere::new(0.045).mesh().ico(1).unwrap());
    let material = materials.add(StandardMaterial {
        base_color: theme::GOLD,
        emissive: LinearRgba::new(1.4, 0.95, 0.35, 1.0),
        unlit: true,
        ..default()
    });
    let mut state = 0x1234_5678u32;
    let mut next = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        (state >> 8) as f32 / 16_777_216.0
    };
    for i in 0..40 {
        let angle = (i as f32 / 40.0) * std::f32::consts::TAU;
        let radius = 9.0 + next() * 26.0;
        commands.spawn((
            Mote {
                phase: next() * std::f32::consts::TAU,
                radius,
                height: 0.7 + next() * 3.8,
                speed: 0.25 + next() * 0.45,
                center: Vec2::new(angle.cos() * radius * 0.55, angle.sin() * radius * 0.55),
            },
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_xyz(0.0, 2.0, 0.0),
            Visibility::Visible,
        ));
    }
}

fn animate_motes(time: Res<Time>, mut motes: Query<(&Mote, &mut Transform)>) {
    let t = time.elapsed_secs();
    for (mote, mut transform) in &mut motes {
        let angle = t * mote.speed + mote.phase;
        let x = mote.center.x + angle.cos() * mote.radius * 0.55;
        let z = mote.center.y + angle.sin() * mote.radius * 0.55;
        let y = mote.height + (t * 0.9 + mote.phase).sin() * 0.35;
        transform.translation = Vec3::new(x, y, z);
        let pulse = 0.65 + (t * 2.4 + mote.phase * 3.0).sin() * 0.35;
        transform.scale = Vec3::splat(pulse);
    }
}

fn animate_water(
    time: Res<Time>,
    mut surfaces: Query<&mut Transform, With<WaterSurface>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    query: Query<&MeshMaterial3d<StandardMaterial>, With<WaterSurface>>,
) {
    let t = time.elapsed_secs();
    for mut transform in &mut surfaces {
        transform.translation.y = WATER_LEVEL + (t * 0.8).sin() * 0.025;
    }
    for handle in &query {
        if let Some(mut material) = materials.get_mut(&handle.0) {
            let shimmer = 0.5 + (t * 1.3).sin() * 0.5;
            material.emissive =
                LinearRgba::new(0.0, 0.03 + 0.012 * shimmer, 0.045 + 0.015 * shimmer, 1.0);
        }
    }
}

fn apply_quality(
    settings: Res<GameSettings>,
    mut suns: Query<&mut DirectionalLight, With<Sun>>,
    mut motes: Query<&mut Visibility, With<Mote>>,
    mut cameras: Query<&mut Msaa, With<Camera3d>>,
) {
    if !settings.is_changed() {
        return;
    }
    let high = settings.quality == Quality::High;
    for mut light in &mut suns {
        light.shadow_maps_enabled = high;
    }
    for mut msaa in &mut cameras {
        *msaa = if high { Msaa::Sample4 } else { Msaa::Off };
    }
    for (index, mut visibility) in motes.iter_mut().enumerate() {
        let visible = match settings.quality {
            Quality::Low => index % 3 == 0,
            Quality::Medium => index % 2 == 0,
            Quality::High => true,
        };
        *visibility = if visible {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}

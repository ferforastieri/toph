use super::*;

pub(super) fn build_assets(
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

pub(super) fn spawn_plaza(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    assets: &WorldAssets,
) {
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

#[derive(Resource)]
pub(super) struct FarProps(pub WorldAssets);

/// Budget scene construction and unload distant props. Physics always uses
/// the complete shared layout. Hysteresis avoids churn at cell boundaries.
#[allow(clippy::too_many_arguments)]
pub(super) fn stream_props(
    mut commands: Commands,
    assets: Res<WorldAssets>,
    far: Res<FarProps>,
    world: Res<GameWorldMap>,
    rig: Res<CameraRig>,
    settings: Res<toph_game_core::GameSettings>,
    frame: Res<toph_game_core::FrameBudget>,
    mut active: Local<std::collections::HashMap<usize, (Entity, bool)>>,
) {
    use toph_game_core::Quality;
    let radius = match settings.quality {
        _ if frame.constrained() => 26.,
        Quality::Low => 32.,
        Quality::Medium => 48.,
        Quality::High => 90.,
    };
    let mut budget = 8;
    for (index, prop) in world.0.props.iter().enumerate() {
        let distance = (rig.focus.x - prop.x).hypot(rig.focus.z - prop.z);
        if distance > radius + 6.
            && let Some((entity, _)) = active.remove(&index)
        {
            commands.entity(entity).try_despawn();
        }
        if distance > radius || budget == 0 {
            continue;
        }
        let threshold = radius * 0.55;
        let distant = match active.get(&index) {
            Some((entity, old)) => {
                if (*old && distance > threshold - 3.) || (!*old && distance < threshold + 3.) {
                    continue;
                }
                commands.entity(*entity).try_despawn();
                !old
            }
            None => distance > threshold,
        };
        let lod = if distant { &far.0 } else { &*assets };
        let transform = Transform::from_xyz(prop.x, ground_height(prop.x, prop.z), prop.z)
            .with_rotation(Quat::from_rotation_y(prop.yaw))
            .with_scale(Vec3::splat(prop.scale));
        let id = commands
            .spawn((transform, Visibility::default()))
            .with_children(|parent| {
                props::spawn_prop(parent, lod, &prop.kind, index as u32);
            })
            .id();
        active.insert(index, (id, distant));
        budget -= 1;
    }
}

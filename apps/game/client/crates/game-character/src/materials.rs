use super::*;

pub(super) fn build_visual_assets(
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

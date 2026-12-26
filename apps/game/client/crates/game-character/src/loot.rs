use super::*;

#[allow(clippy::type_complexity)]
pub(super) fn spawn_loot_visual(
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

pub(super) fn animate_loot(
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

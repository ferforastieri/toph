use super::*;

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn spawn_node_visual(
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

pub(super) fn update_node_visuals(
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

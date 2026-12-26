use super::*;

#[allow(clippy::type_complexity)]
pub(super) fn update_nameplates(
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

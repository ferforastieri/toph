use super::*;

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn update_nameplates(
    mut commands: Commands,
    orbit: Res<CameraOrbit>,
    window: Single<&Window>,
    panels: Query<(&ComputedNode, &UiGlobalTransform, &InheritedVisibility), With<theme::HudPanel>>,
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
    let Some(viewport) = camera.logical_viewport_size() else {
        return;
    };
    let scale = window.size() / viewport.max(Vec2::ONE);
    let occupied: Vec<_> = panels
        .iter()
        .filter(|(_, _, visible)| visible.get())
        .map(|(node, transform, _)| {
            let units = node.inverse_scale_factor();
            Rect::from_center_size(transform.translation * units, node.size() * units)
        })
        .collect();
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
                    Vec3::new(position.x, position.height() + 2.35, position.z),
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
                    Vec3::new(position.x, position.height() + 2.35, position.z),
                    format!("Sombra · Nv. {} · {} PV", info.level, health.hp.max(0)),
                    Color::srgb(0.82, 0.90, 0.97),
                )
            }
        };
        let Ok(screen) = camera.world_to_viewport(camera_transform, world_position) else {
            *visibility = Visibility::Hidden;
            continue;
        };
        let screen = screen * scale;
        if **text != label_text {
            **text = label_text;
        }
        color.0 = label_color;
        let half_width = if label.kind == VisualKind::Player {
            170.0
        } else {
            130.0
        };
        let bounds = Rect::from_center_size(screen, Vec2::new(half_width * 2., 22.));
        if bounds.min.x < 0.
            || bounds.max.x > window.width()
            || occupied
                .iter()
                .any(|panel| !bounds.intersect(*panel).is_empty())
        {
            *visibility = Visibility::Hidden;
            continue;
        }
        *visibility = Visibility::Visible;
        node.left = px(screen.x - half_width);
        node.top = px(screen.y - 10.0);
    }
}

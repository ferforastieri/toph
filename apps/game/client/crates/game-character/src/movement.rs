use super::*;

pub(super) fn sync_visual_roots(
    time: Res<Time>,
    mut roots: Query<(&mut Transform, &mut VisualRoot, &Position)>,
) {
    let dt = time.delta_secs().max(0.0001);
    for (mut transform, mut root, position) in &mut roots {
        let delta = Position::new(position.x - root.last.x, position.z - root.last.z);
        let distance = delta.x.hypot(delta.z);
        let instant_speed = distance / dt;
        root.speed = root.speed * 0.7 + instant_speed.min(12.0) * 0.3;
        if distance > 0.001 {
            let target_yaw = delta.x.atan2(delta.z);
            let mut diff = target_yaw - root.yaw;
            while diff > std::f32::consts::PI {
                diff -= std::f32::consts::TAU;
            }
            while diff < -std::f32::consts::PI {
                diff += std::f32::consts::TAU;
            }
            root.yaw += diff * (1.0 - (-dt * 14.0).exp());
            root.last = *position;
        } else if distance > 0.0 {
            root.last = *position;
        }
        let y = ground_height(position.x, position.z);
        transform.translation = Vec3::new(position.x, y, position.z);
        transform.rotation = Quat::from_rotation_y(root.yaw + MODEL_YAW_OFFSET);
    }
}

pub(super) fn update_local_visibility(
    orbit: Res<CameraOrbit>,
    mut locals: Query<&mut Visibility, (With<PlayerVisual>, With<Predicted>)>,
) {
    let visible = if orbit.first_person {
        Visibility::Hidden
    } else {
        Visibility::Visible
    };
    for mut visibility in &mut locals {
        if *visibility != visible {
            *visibility = visible;
        }
    }
}

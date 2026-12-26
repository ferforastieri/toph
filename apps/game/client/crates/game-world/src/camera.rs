use super::*;

#[allow(clippy::too_many_arguments)]
pub(super) fn update_camera(
    time: Res<Time>,
    pads: Query<&Gamepad>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<bevy::input::mouse::AccumulatedMouseMotion>,
    keys: Res<ButtonInput<KeyCode>>,
    mut orbit: ResMut<CameraOrbit>,
    mut rig: ResMut<CameraRig>,
    mut camera: Query<&mut Transform, With<Camera3d>>,
    local: Query<&Position, With<Controlled>>,
    world: Res<GameWorldMap>,
) {
    let dt = time.delta_secs().min(0.1);
    if mouse.pressed(MouseButton::Right) {
        orbit.yaw -= motion.delta.x * 0.005;
        orbit.pitch += motion.delta.y * 0.005;
    }
    if let Some(pad) = pads.iter().next() {
        let axis = pad.right_stick();
        orbit.yaw -= axis.x * dt * 2.;
        orbit.pitch -= axis.y * dt;
    }
    if keys.pressed(KeyCode::KeyQ) {
        orbit.yaw += 1.7 * dt;
    }
    if keys.pressed(KeyCode::KeyT) {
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
        |position| Vec3::new(position.x, position.height(), position.z),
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

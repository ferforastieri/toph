use super::*;

pub(super) fn on_attack(
    _: On<Activate>,
    mut touch: ResMut<GameTouchInput>,
    mut queue: ResMut<SfxQueue>,
) {
    touch.attack_pressed = true;
    queue.push(Sfx::Click);
}

pub(super) fn on_skill(
    _: On<Activate>,
    mut touch: ResMut<GameTouchInput>,
    mut queue: ResMut<SfxQueue>,
) {
    touch.skill_pressed = true;
    queue.push(Sfx::Click);
}

pub(super) fn on_interact(
    _: On<Activate>,
    mut touch: ResMut<GameTouchInput>,
    mut queue: ResMut<SfxQueue>,
) {
    touch.interact_pressed = true;
    queue.push(Sfx::Click);
}

pub(super) fn on_drink(
    _: On<Activate>,
    mut touch: ResMut<GameTouchInput>,
    mut queue: ResMut<SfxQueue>,
) {
    touch.drink_pressed = true;
    queue.push(Sfx::Click);
}

pub(super) fn on_touch_click(_: On<Activate>, mut queue: ResMut<SfxQueue>) {
    queue.push(Sfx::Click);
}

pub(super) fn touch_controls(
    time: Res<Time>,
    dpad: Query<(&DpadButton, Has<Pressed>)>,
    camera: Query<(&CameraControl, Has<Pressed>)>,
    mut touch: ResMut<GameTouchInput>,
    mut orbit: ResMut<CameraOrbit>,
) {
    touch.climb = 0;
    let mut right = 0.0;
    let mut forward = 0.0;
    let mut sprint = false;
    for (button, pressed) in &dpad {
        if !pressed {
            continue;
        }
        match button {
            DpadButton::Forward => forward += 1.0,
            DpadButton::Back => forward -= 1.0,
            DpadButton::Left => right -= 1.0,
            DpadButton::Right => right += 1.0,
            DpadButton::Up => touch.climb += 1,
            DpadButton::Down => touch.climb -= 1,
            DpadButton::Sprint => sprint = true,
        }
    }
    touch.move_x = right;
    touch.move_y = forward;
    touch.sprint = sprint;
    let dt = time.delta_secs().min(0.1);
    for (control, pressed) in &camera {
        if !pressed {
            continue;
        }
        match control {
            CameraControl::RotateLeft => orbit.yaw += 1.8 * dt,
            CameraControl::RotateRight => orbit.yaw -= 1.8 * dt,
            CameraControl::ZoomIn => orbit.distance = (orbit.distance - 8.0 * dt).clamp(5.5, 15.5),
            CameraControl::ZoomOut => orbit.distance = (orbit.distance + 8.0 * dt).clamp(5.5, 15.5),
        }
    }
}

pub(super) fn touch_buttons(root: &mut Spawner<'_>) {
    // ----- Touch controls: D-pad bottom-left -----
    root.spawn((
        TouchOnly,
        Node {
            position_type: PositionType::Absolute,
            left: px(10.0),
            bottom: px(12.0),
            width: px(156.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(6.0),
            ..default()
        },
        Visibility::Hidden,
    ))
    .with_children(|pad| {
        pad.spawn(Node {
            column_gap: px(4.),
            ..default()
        })
        .with_children(|row| {
            ui_button(row, "G", 42., 34., false)
                .observe(|_: On<Activate>, mut t: ResMut<GameTouchInput>| t.mount = !t.mount);
            ui_button(row, "+Y", 42., 34., false).insert(DpadButton::Up);
            ui_button(row, "-Y", 42., 34., false).insert(DpadButton::Down);
        });
        ui_button(pad, "^", 48.0, 48.0, false)
            .insert(DpadButton::Forward)
            .observe(on_touch_click);
        pad.spawn(Node {
            column_gap: px(6.0),
            ..default()
        })
        .with_children(|row| {
            ui_button(row, "<", 48.0, 48.0, false)
                .insert(DpadButton::Left)
                .observe(on_touch_click);
            ui_button(row, "v", 48.0, 48.0, false)
                .insert(DpadButton::Back)
                .observe(on_touch_click);
            ui_button(row, ">", 48.0, 48.0, false)
                .insert(DpadButton::Right)
                .observe(on_touch_click);
        });
        ui_button(pad, "CORRER", 104.0, 34.0, false)
            .insert(DpadButton::Sprint)
            .observe(on_touch_click);
    });

    // ----- Touch actions and camera buttons bottom-right -----
    root.spawn((
        TouchOnly,
        Node {
            position_type: PositionType::Absolute,
            right: px(10.0),
            bottom: px(12.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::FlexEnd,
            row_gap: px(6.0),
            ..default()
        },
        Visibility::Hidden,
    ))
    .with_children(|touch| {
        touch
            .spawn(Node {
                column_gap: px(6.),
                ..default()
            })
            .with_children(|row| {
                ui_button(row, "MODO", 86., 34., false).observe(
                    |_: On<Activate>, mut t: ResMut<GameTouchInput>| t.hostile = !t.hostile,
                );
                ui_button(row, "PVP", 86., 34., false)
                    .observe(|_: On<Activate>, mut t: ResMut<GameTouchInput>| t.pvp_pressed = true);
            });
        touch
            .spawn(Node {
                column_gap: px(6.0),
                ..default()
            })
            .with_children(|row| {
                ui_button(row, "<", 36.0, 36.0, false)
                    .insert(CameraControl::RotateLeft)
                    .observe(on_touch_click);
                ui_button(row, ">", 36.0, 36.0, false)
                    .insert(CameraControl::RotateRight)
                    .observe(on_touch_click);
                ui_button(row, "-", 36.0, 36.0, false)
                    .insert(CameraControl::ZoomIn)
                    .observe(on_touch_click);
                ui_button(row, "+", 36.0, 36.0, false)
                    .insert(CameraControl::ZoomOut)
                    .observe(on_touch_click);
            });
        touch
            .spawn(Node {
                column_gap: px(6.0),
                ..default()
            })
            .with_children(|row| {
                ui_button(row, "ATACAR", 86.0, 56.0, true).observe(on_attack);
                ui_button(row, "HABILIDADE", 96.0, 56.0, false).observe(on_skill);
            });
        touch
            .spawn(Node {
                column_gap: px(6.0),
                ..default()
            })
            .with_children(|row| {
                ui_button(row, "COLETAR", 96.0, 54.0, false).observe(on_interact);
                ui_button(row, "POÇÃO", 86.0, 54.0, false).observe(on_drink);
            });
    });
}

use bevy::prelude::*;
use toph_game_core::{
    CameraOrbit, GameSettings, GameTouchInput, PlayerInput, quantize_world_input,
};

#[derive(Resource, Default)]
pub(super) struct PendingActions {
    stick: Vec2,
    climb: i8,
    sprint: bool,
    pvp: bool,
    attack: bool,
    skill: bool,
    interact: bool,
    drink: bool,
}

pub(super) fn latch_actions(
    keys: Res<ButtonInput<KeyCode>>,
    settings: Res<GameSettings>,
    pads: Query<&Gamepad>,
    mut touch: ResMut<GameTouchInput>,
    mut pending: ResMut<PendingActions>,
) {
    if settings.menu_open {
        touch.pvp_pressed = false;
        touch.attack_pressed = false;
        touch.skill_pressed = false;
        touch.interact_pressed = false;
        touch.drink_pressed = false;
        return;
    }
    pending.stick = Vec2::ZERO;
    pending.climb = 0;
    pending.sprint = false;
    if let Some(pad) = pads.iter().next() {
        use GamepadButton::*;
        pending.stick = pad.left_stick();
        pending.climb = i8::from(pad.pressed(DPadUp)) - i8::from(pad.pressed(DPadDown));
        pending.sprint = pad.pressed(LeftTrigger);
        pending.attack |= pad.just_pressed(South);
        pending.skill |= pad.just_pressed(West);
        pending.drink |= pad.just_pressed(North);
        pending.interact |= pad.just_pressed(East);
        pending.pvp |= pad.just_pressed(RightTrigger);
        if pad.just_pressed(DPadRight) {
            touch.mount = !touch.mount;
        }
        if pad.just_pressed(DPadLeft) {
            touch.hostile = !touch.hostile;
        }
    }
    if keys.just_pressed(KeyCode::KeyG) {
        touch.mount = !touch.mount;
    }
    if keys.just_pressed(KeyCode::KeyH) {
        touch.hostile = !touch.hostile;
    }
    pending.pvp |= keys.just_pressed(KeyCode::KeyX) || std::mem::take(&mut touch.pvp_pressed);
    pending.attack |= keys.just_pressed(KeyCode::Space) || touch.attack_pressed;
    pending.skill |= keys.just_pressed(KeyCode::KeyF) || touch.skill_pressed;
    // Holding the PvP modifier lets the skill key arrive on a later frame.
    pending.pvp |= pending.skill && keys.pressed(KeyCode::KeyX);
    pending.interact |= keys.just_pressed(KeyCode::KeyE) || touch.interact_pressed;
    pending.drink |= keys.just_pressed(KeyCode::KeyR) || touch.drink_pressed;
    touch.attack_pressed = false;
    touch.skill_pressed = false;
    touch.interact_pressed = false;
    touch.drink_pressed = false;
}

pub(super) fn read_input(
    keys: &ButtonInput<KeyCode>,
    touch: &GameTouchInput,
    orbit: &CameraOrbit,
    pending: &mut PendingActions,
) -> PlayerInput {
    let attack = std::mem::take(&mut pending.attack);
    let skill = std::mem::take(&mut pending.skill);
    let interact = std::mem::take(&mut pending.interact);
    let drink = std::mem::take(&mut pending.drink);
    let touch_sprint = touch.sprint;

    let mut right = pending.stick.x;
    let mut forward = pending.stick.y;
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
        right += 1.0;
    }
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
        right -= 1.0;
    }
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
        forward += 1.0;
    }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
        forward -= 1.0;
    }
    if touch.move_x != 0.0 || touch.move_y != 0.0 {
        right = (right + touch.move_x).clamp(-1.0, 1.0);
        forward = (forward + touch.move_y).clamp(-1.0, 1.0);
    }
    let sprint = keys.pressed(KeyCode::ShiftLeft)
        || keys.pressed(KeyCode::ShiftRight)
        || touch_sprint
        || pending.sprint;
    let (x, z) = quantize_world_input(right, forward, orbit.yaw);
    PlayerInput {
        x,
        z,
        sprint,
        mount: touch.mount,
        climb: (i8::from(keys.pressed(KeyCode::PageUp))
            - i8::from(keys.pressed(KeyCode::PageDown))
            + touch.climb
            + pending.climb)
            .clamp(-1, 1),
        pvp: std::mem::take(&mut pending.pvp),
        hostile: touch.hostile,
        attack,
        skill,
        interact,
        drink,
    }
}

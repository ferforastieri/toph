use bevy::prelude::*;
use toph_game_core::{
    CameraOrbit, GameSettings, GameTouchInput, PlayerInput, quantize_world_input,
};

#[derive(Resource, Default)]
pub(super) struct PendingActions {
    attack: bool,
    skill: bool,
    interact: bool,
    drink: bool,
}

pub(super) fn latch_actions(
    keys: Res<ButtonInput<KeyCode>>,
    settings: Res<GameSettings>,
    mut touch: ResMut<GameTouchInput>,
    mut pending: ResMut<PendingActions>,
) {
    if settings.menu_open {
        touch.attack_pressed = false;
        touch.skill_pressed = false;
        touch.interact_pressed = false;
        touch.drink_pressed = false;
        return;
    }
    pending.attack |= keys.just_pressed(KeyCode::Space) || touch.attack_pressed;
    pending.skill |= keys.just_pressed(KeyCode::KeyF) || touch.skill_pressed;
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

    let mut right = 0.0;
    let mut forward = 0.0;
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
    let sprint =
        keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight) || touch_sprint;
    let (x, z) = quantize_world_input(right, forward, orbit.yaw);
    PlayerInput {
        x,
        z,
        sprint,
        attack,
        skill,
        interact,
        drink,
    }
}

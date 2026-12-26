use super::*;

pub(super) fn configure_input_delay(mut commands: Commands) {
    commands.insert_resource(
        InputTimelineConfig::default().with_input_delay(InputDelayConfig::no_input_delay()),
    );
}

pub(super) fn handle_controlled_spawn(trigger: On<Add<Controlled>>, mut commands: Commands) {
    commands
        .entity(trigger.entity)
        .insert(InputMarker::<PlayerInput>::default());
}

pub(super) fn predict_movement(
    world: Res<GameWorldMap>,
    mut query: Query<(&mut Position, &ActionState<PlayerInput>, &PlayerVitals), With<Predicted>>,
) {
    for (mut position, input, vitals) in &mut query {
        if vitals.alive {
            apply_player_input(&world.0, &mut position, &input.0, vitals.level);
        }
    }
}

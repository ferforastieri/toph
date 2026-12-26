//! Keep UI and picking at native resolution while scaling the 3D pass.
use super::*;
use bevy::{camera::RenderTarget, render::render_resource::TextureFormat};

#[derive(Component)]
pub(super) struct WorldFrame;

pub(super) fn setup(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Camera {
            order: 1,
            ..default()
        },
        IsDefaultUiCamera,
        Msaa::Off,
    ));
    commands.spawn((
        WorldFrame,
        Node {
            position_type: PositionType::Absolute,
            width: percent(100.),
            height: percent(100.),
            ..default()
        },
        GlobalZIndex(-1),
        Pickable::IGNORE,
        ImageNode::default(),
    ));
}

pub(super) fn adapt(
    time: Res<Time<Real>>,
    settings: Res<GameSettings>,
    window: Single<&Window>,
    mut target: Single<&mut RenderTarget, With<Camera3d>>,
    mut frame: Single<&mut ImageNode, With<WorldFrame>>,
    mut images: ResMut<Assets<Image>>,
    mut budget: ResMut<toph_game_core::FrameBudget>,
) {
    let physical = window.physical_size();
    if physical.min_element() == 0 {
        return;
    }
    let size = budget.measure(time.delta_secs(), physical, settings.quality);
    if images
        .get(&frame.image)
        .is_some_and(|image| image.size() == size)
    {
        return;
    }
    let image = images.add(Image::new_target_texture(
        size.x,
        size.y,
        TextureFormat::Rgba8UnormSrgb,
        None,
    ));
    **target = RenderTarget::Image(image.clone().into());
    frame.image = image;
}

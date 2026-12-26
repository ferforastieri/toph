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

#[derive(Default)]
pub(super) struct Budget {
    elapsed: f32,
    frames: u32,
    steps: u32,
    size: UVec2,
}

impl Budget {
    fn measure(&mut self, dt: f32, physical: UVec2, quality: Quality) -> UVec2 {
        // Skip suspended tabs. Change by at most one step every two seconds.
        if dt > 0. && dt < 1. {
            self.elapsed += dt;
            self.frames += 1;
        }
        if self.elapsed >= 2. {
            let fps = self.frames as f32 / self.elapsed;
            if fps < 45. {
                self.steps = (self.steps + 1).min(3);
            } else if fps > 57. {
                self.steps = self.steps.saturating_sub(1);
            }
            self.elapsed = 0.;
            self.frames = 0;
        }
        let max_pixels: f32 = match quality {
            Quality::Low => 921_600.,
            Quality::Medium => 2_073_600.,
            Quality::High => 3_686_400.,
        };
        let pixels = physical.as_vec2();
        let scale =
            (max_pixels / (pixels.x * pixels.y)).sqrt().min(1.) * (1. - self.steps as f32 * 0.1);
        (pixels * scale).round().as_uvec2().max(UVec2::ONE)
    }
}

pub(super) fn adapt(
    time: Res<Time<Real>>,
    settings: Res<GameSettings>,
    window: Single<&Window>,
    mut target: Single<&mut RenderTarget, With<Camera3d>>,
    mut frame: Single<&mut ImageNode, With<WorldFrame>>,
    mut images: ResMut<Assets<Image>>,
    mut budget: Local<Budget>,
) {
    let physical = window.physical_size();
    if physical.min_element() == 0 {
        return;
    }
    let size = budget.measure(time.delta_secs(), physical, settings.quality);
    if size == budget.size {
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
    budget.size = size;
}

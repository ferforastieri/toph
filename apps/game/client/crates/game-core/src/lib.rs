pub mod bootstrap;
mod camera;
mod frame_budget;
pub use frame_budget::FrameBudget;
pub mod theme;
pub use camera::*;
mod feedback;
pub use feedback::*;
mod settings;
pub use settings::*;
use std::sync::Arc;

use bevy::prelude::*;
pub use lightyear::prelude::{Controlled, Interpolated, Predicted};
pub use toph_game_protocol::*;
pub use toph_simulation::*;

/// Shared, immutable world data used by client movement prediction, rendering
/// and UI (minimap).
#[derive(Resource, Clone)]
pub struct GameWorldMap(pub Arc<WorldMap>);

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum SessionPhase {
    #[default]
    Connecting,
    Authenticating,
    Playing,
    Error(String),
    Disconnected,
}

#[derive(Resource, Clone, Debug, Default)]
pub struct SessionState {
    pub town: TownView,
    pub party: Vec<String>,
    pub invitation: String,
    pub request: Option<TownRequest>,
    pub phase: SessionPhase,
    pub auth: Option<AuthSuccess>,
    pub progress: PlayerProgress,
    pub server_name: String,
    pub locale: String,
}

impl SessionState {
    pub fn error_code(&self) -> Option<&str> {
        match &self.phase {
            SessionPhase::Error(code) => Some(code),
            _ => None,
        }
    }
}

#[derive(Resource, Clone, Debug, Default)]
pub struct GameTouchInput {
    pub mount: bool,
    pub climb: i8,
    pub hostile: bool,
    pub pvp_pressed: bool,
    pub move_x: f32,
    pub move_y: f32,
    pub sprint: bool,
    pub attack_pressed: bool,
    pub skill_pressed: bool,
    pub interact_pressed: bool,
    pub drink_pressed: bool,
}

#[derive(Resource, Clone, Debug, Default)]
pub struct NetStats {
    pub sent: u64,
    pub received: u64,
    pub lost: u64,
    pub acked: u64,
    pub corrected_ticks: u64,
    pub frame_ms: f32,
    pub connected: bool,
    pub rtt_ms: f32,
    pub jitter_ms: f32,
    pub fps: f32,
    pub tick_hz: u32,
    pub peak_tick_us: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_relative_axes_map_to_expected_world_directions() {
        assert_eq!(quantize_world_input(0.0, 1.0, 0.0), (0, -1));
        assert_eq!(quantize_world_input(1.0, 0.0, 0.0), (1, 0));
        assert_eq!(
            quantize_world_input(0.0, 1.0, std::f32::consts::FRAC_PI_2),
            (-1, 0)
        );
        assert_eq!(quantize_world_input(0.0, 0.0, 1.0), (0, 0));
        assert_eq!(quantize_world_input(0.707, 0.707, 0.0), (1, -1));
    }
}

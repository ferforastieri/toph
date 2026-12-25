use std::sync::Arc;

use bevy::prelude::*;
pub use lightyear::prelude::{Controlled, Interpolated, Predicted};
pub use toph_game_protocol::*;
pub use toph_simulation::*;

/// Shared palette derived from the portal identity (jade, ancient gold and ink).
pub mod theme {
    use bevy::prelude::Color;

    pub const INK: Color = Color::srgb(0.025, 0.085, 0.075);
    pub const PANEL: Color = Color::srgba(0.02, 0.09, 0.08, 0.86);
    pub const PANEL_LIGHT: Color = Color::srgba(0.06, 0.18, 0.16, 0.9);
    pub const JADE: Color = Color::srgb(0.22, 0.76, 0.60);
    pub const JADE_DARK: Color = Color::srgb(0.06, 0.34, 0.29);
    pub const GOLD: Color = Color::srgb(0.95, 0.76, 0.40);
    pub const PARCHMENT: Color = Color::srgb(0.96, 0.91, 0.80);
    pub const MUTED: Color = Color::srgb(0.68, 0.76, 0.72);
    pub const CRIMSON: Color = Color::srgb(0.88, 0.30, 0.28);
    pub const MANA: Color = Color::srgb(0.36, 0.60, 0.97);
    pub const XP: Color = Color::srgb(0.95, 0.74, 0.30);
    pub const HP: Color = Color::srgb(0.82, 0.26, 0.26);
}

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
    pub phase: SessionPhase,
    pub auth: Option<AuthSuccess>,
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

/// Orbit/first-person camera state shared between the camera rig, input
/// direction calculation and the character visibility system.
#[derive(Resource, Clone, Debug)]
pub struct CameraOrbit {
    /// Rotation around Y. At 0 the camera is south of the player looking north (-Z).
    pub yaw: f32,
    /// Elevation angle in radians.
    pub pitch: f32,
    pub distance: f32,
    pub first_person: bool,
}

impl Default for CameraOrbit {
    fn default() -> Self {
        Self {
            yaw: 0.0,
            pitch: 0.48,
            distance: 12.0,
            first_person: false,
        }
    }
}

impl CameraOrbit {
    /// Converts local screen-space axes (right, forward) into a world XZ direction.
    pub fn world_direction(&self, right: f32, forward: f32) -> (f32, f32) {
        let (sin, cos) = (self.yaw.sin(), self.yaw.cos());
        let x = right * cos - forward * sin;
        let z = -right * sin - forward * cos;
        (x, z)
    }
}

/// Quantizes analog/stick axes into the 8-direction world input expected by
/// the shared deterministic movement rule.
pub fn quantize_world_input(right: f32, forward: f32, yaw: f32) -> (i8, i8) {
    let orbit = CameraOrbit { yaw, ..default() };
    let (x, z) = orbit.world_direction(right, forward);
    let length = (x * x + z * z).sqrt();
    if length < 0.15 {
        return (0, 0);
    }
    let nx = x / length;
    let nz = z / length;
    let axis = |value: f32| {
        if value > 0.414 {
            1
        } else if value < -0.414 {
            -1
        } else {
            0
        }
    };
    (axis(nx), axis(nz))
}

#[derive(Resource, Clone, Debug, Default)]
pub struct GameTouchInput {
    pub move_x: f32,
    pub move_y: f32,
    pub sprint: bool,
    pub attack_pressed: bool,
    pub skill_pressed: bool,
    pub interact_pressed: bool,
    pub drink_pressed: bool,
}

#[derive(Clone, Debug)]
pub struct NoticeEntry {
    pub text: String,
    pub tone: toph_simulation::NoticeTone,
    pub ttl: f32,
}

#[derive(Resource, Default)]
pub struct NoticeFeed(pub Vec<NoticeEntry>);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sfx {
    Click,
    Swing,
    Hit,
    Pickup,
    Heal,
    LevelUp,
    Error,
}

#[derive(Resource, Default)]
pub struct SfxQueue(pub Vec<Sfx>);

impl SfxQueue {
    pub fn push(&mut self, sfx: Sfx) {
        if self.0.len() >= 12 {
            self.0.remove(0);
        }
        self.0.push(sfx);
    }
}

impl NoticeFeed {
    pub fn push(&mut self, text: String, tone: toph_simulation::NoticeTone) {
        if self.0.len() >= 6 {
            self.0.remove(0);
        }
        self.0.push(NoticeEntry {
            text,
            tone,
            ttl: 5.0,
        });
    }
}

#[derive(Resource, Clone, Debug, Default)]
pub struct NetStats {
    pub connected: bool,
    pub rtt_ms: f32,
    pub jitter_ms: f32,
    pub fps: f32,
    pub tick_hz: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quality {
    Low,
    Medium,
    High,
}

#[derive(Resource, Clone, Debug)]
pub struct GameSettings {
    pub master_volume: f32,
    pub music_volume: f32,
    pub sfx_volume: f32,
    pub quality: Quality,
    pub menu_open: bool,
    pub map_open: bool,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            master_volume: 0.8,
            music_volume: 0.55,
            sfx_volume: 0.8,
            quality: Quality::Medium,
            menu_open: false,
            map_open: false,
        }
    }
}

impl GameSettings {
    pub fn music_gain(&self) -> f32 {
        self.master_volume * self.music_volume
    }

    pub fn sfx_gain(&self) -> f32 {
        self.master_volume * self.sfx_volume
    }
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

use super::*;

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

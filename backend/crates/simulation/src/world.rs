use crate::Position;
use serde::{Deserialize, Serialize};

/// Player collision radius in world units (meters).
pub const PLAYER_RADIUS: f32 = 0.42;
/// Fixed simulation step; the client prediction and the server authority share it.
pub const TICK_HZ: u32 = 60;
pub const TICK_DELTA: f32 = 1.0 / TICK_HZ as f32;
/// Base movement speeds in meters per second.
pub const WALK_SPEED: f32 = 4.4;
pub const SPRINT_SPEED: f32 = 6.6;
/// Above this radius from the plaza center the island slopes into the water.
pub const SHORE_RADIUS: f32 = 38.0;
pub const WATER_LEVEL: f32 = -0.45;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct WorldMap {
    pub id: String,
    pub name: String,
    pub spawn: [f32; 2],
    pub bounds_radius: f32,
    pub water_level: f32,
    pub mobs: Vec<MobSpawn>,
    pub nodes: Vec<NodeSpawn>,
    pub props: Vec<Prop>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct MobSpawn {
    pub kind: String,
    pub x: f32,
    pub z: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct NodeSpawn {
    pub kind: String,
    pub x: f32,
    pub z: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Prop {
    pub kind: String,
    pub x: f32,
    pub z: f32,
    #[serde(default)]
    pub yaw: f32,
    #[serde(default = "default_scale")]
    pub scale: f32,
}

fn default_scale() -> f32 {
    1.0
}

impl WorldMap {
    /// Loads a bundled world by id. Only regions shipped in the binary exist here.
    pub fn load(id: &str) -> Option<Self> {
        match id {
            "solmar" => Some(Self::solmar()),
            _ => None,
        }
    }

    pub fn solmar() -> Self {
        let map: Self = serde_json::from_str(include_str!("../assets/worlds/solmar.json"))
            .expect("bundled solmar world must be valid JSON");
        map.validate().expect("bundled solmar world must be valid");
        map
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.id.is_empty() || self.name.is_empty() {
            return Err("world id and name are required".into());
        }
        if !self.bounds_radius.is_finite() || self.bounds_radius <= 1.0 {
            return Err("bounds_radius must be finite and greater than 1".into());
        }
        if self.spawn.iter().any(|v| !v.is_finite()) {
            return Err("spawn must be finite".into());
        }
        if !self.is_free(self.spawn[0], self.spawn[1], PLAYER_RADIUS) {
            return Err("spawn is not free".into());
        }
        for (label, x, z) in self
            .mobs
            .iter()
            .map(|m| ("mob", m.x, m.z))
            .chain(self.nodes.iter().map(|n| ("node", n.x, n.z)))
        {
            if !x.is_finite() || !z.is_finite() || !self.is_free(x, z, 0.2) {
                return Err(format!("{label} at ({x}, {z}) is not on free ground"));
            }
        }
        for prop in &self.props {
            if !prop.x.is_finite() || !prop.z.is_finite() || !prop.scale.is_finite() {
                return Err("props must have finite coordinates and scale".into());
            }
        }
        Ok(())
    }

    pub fn spawn(&self) -> Position {
        Position {
            x: self.spawn[0],
            z: self.spawn[1],
        }
    }

    pub fn mob_position(&self, index: usize) -> Option<Position> {
        self.mobs
            .get(index)
            .map(|mob| Position { x: mob.x, z: mob.z })
    }

    pub fn node_position(&self, index: usize) -> Option<Position> {
        self.nodes.get(index).map(|node| Position {
            x: node.x,
            z: node.z,
        })
    }

    pub fn is_free(&self, x: f32, z: f32, radius: f32) -> bool {
        let resolved = self.resolve_collision(Position { x, z }, radius);
        (resolved.x - x).abs() < 1e-4 && (resolved.z - z).abs() < 1e-4
    }

    /// Pushes a circle of `radius` out of the world bounds and solid props.
    pub fn resolve_collision(&self, position: Position, radius: f32) -> Position {
        let mut resolved = position;
        // Two passes settle corners between two props.
        for _ in 0..2 {
            resolved = self.collision_pass(resolved, radius);
        }
        resolved
    }

    fn collision_pass(&self, mut position: Position, radius: f32) -> Position {
        let max_radius = (self.bounds_radius - radius).max(0.0);
        let length = (position.x * position.x + position.z * position.z).sqrt();
        if length > max_radius && length > 1e-5 {
            let scale = max_radius / length;
            position.x *= scale;
            position.z *= scale;
        }
        for prop in &self.props {
            let Some(footprint) = prop.footprint() else {
                continue;
            };
            let dx = position.x - prop.x;
            let dz = position.z - prop.z;
            let (cos, sin) = (prop.yaw.cos(), prop.yaw.sin());
            // World -> prop local space (inverse of Bevy's Y rotation on the XZ plane).
            let local = Position {
                x: dx * cos - dz * sin,
                z: dx * sin + dz * cos,
            };
            let resolved = footprint.push_out(local, radius);
            if (resolved.x - local.x).abs() > 1e-6 || (resolved.z - local.z).abs() > 1e-6 {
                // Local -> world.
                position.x = prop.x + resolved.x * cos + resolved.z * sin;
                position.z = prop.z - resolved.x * sin + resolved.z * cos;
            }
        }
        position
    }
}

enum Footprint {
    Circle { radius: f32 },
    Box { half_width: f32, half_depth: f32 },
}

impl Prop {
    fn footprint(&self) -> Option<Footprint> {
        let scale = self.scale.max(0.01);
        match self.kind.as_str() {
            "tree" => Some(Footprint::Circle {
                radius: 0.55 * scale,
            }),
            "rock" => Some(Footprint::Circle {
                radius: 0.85 * scale,
            }),
            "pillar" => Some(Footprint::Circle {
                radius: 0.55 * scale,
            }),
            "well" => Some(Footprint::Circle {
                radius: 2.15 * scale,
            }),
            "statue" => Some(Footprint::Circle {
                radius: 0.85 * scale,
            }),
            "gate" => Some(Footprint::Box {
                half_width: 4.8 * scale,
                half_depth: 1.15 * scale,
            }),
            "stall" => Some(Footprint::Box {
                half_width: 2.25 * scale,
                half_depth: 1.45 * scale,
            }),
            _ => None,
        }
    }
}

impl Footprint {
    fn push_out(&self, position: Position, radius: f32) -> Position {
        match self {
            Footprint::Circle { radius: obstacle } => {
                let distance = (position.x * position.x + position.z * position.z).sqrt();
                let minimum = obstacle + radius;
                if distance >= minimum {
                    position
                } else if distance <= 1e-5 {
                    Position { x: minimum, z: 0.0 }
                } else {
                    let scale = minimum / distance;
                    Position {
                        x: position.x * scale,
                        z: position.z * scale,
                    }
                }
            }
            Footprint::Box {
                half_width,
                half_depth,
            } => {
                let closest_x = position.x.clamp(-half_width, *half_width);
                let closest_z = position.z.clamp(-half_depth, *half_depth);
                let dx = position.x - closest_x;
                let dz = position.z - closest_z;
                let distance_sq = dx * dx + dz * dz;
                if distance_sq >= radius * radius {
                    return position;
                }
                if distance_sq > 1e-8 {
                    let distance = distance_sq.sqrt();
                    let push = (radius - distance) / distance;
                    Position {
                        x: position.x + dx * push,
                        z: position.z + dz * push,
                    }
                } else {
                    let overlap_x = *half_width - position.x.abs() + radius;
                    let overlap_z = *half_depth - position.z.abs() + radius;
                    if overlap_x <= overlap_z {
                        Position {
                            x: if position.x >= 0.0 {
                                half_width + radius
                            } else {
                                -half_width - radius
                            },
                            z: position.z,
                        }
                    } else {
                        Position {
                            x: position.x,
                            z: if position.z >= 0.0 {
                                half_depth + radius
                            } else {
                                -half_depth - radius
                            },
                        }
                    }
                }
            }
        }
    }
}

pub fn smoothstep(edge0: f32, edge1: f32, value: f32) -> f32 {
    let t = ((value - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Deterministic terrain height shared by the server (spawn heights) and the
/// client renderer/camera. The plaza is flat at ~0.03 m and the island slopes
/// into the water after `SHORE_RADIUS`.
pub fn ground_height(x: f32, z: f32) -> f32 {
    let radius = (x * x + z * z).sqrt();
    let hills = 0.55 * (x * 0.085).sin() * (z * 0.075).cos() + 0.28 * ((x + z) * 0.13).sin();
    let plaza = smoothstep(14.0, 23.0, radius);
    let edge = smoothstep(SHORE_RADIUS, 45.0, radius);
    let land = hills * plaza * (1.0 - edge) + 0.03 * (1.0 - edge);
    land - 2.6 * edge
}

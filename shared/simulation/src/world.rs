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
            ..Default::default()
        }
    }

    pub fn mob_position(&self, index: usize) -> Option<Position> {
        self.mobs.get(index).map(|mob| Position {
            x: mob.x,
            z: mob.z,
            ..Default::default()
        })
    }

    pub fn node_position(&self, index: usize) -> Option<Position> {
        self.nodes.get(index).map(|node| Position {
            x: node.x,
            z: node.z,
            ..Default::default()
        })
    }

    pub fn is_free(&self, x: f32, z: f32, radius: f32) -> bool {
        let resolved = self.resolve_collision(
            Position {
                x,
                z,
                ..Default::default()
            },
            radius,
        );
        (resolved.x - x).abs() < 1e-4 && (resolved.z - z).abs() < 1e-4
    }

    /// Pushes a circle of `radius` out of the world bounds and solid props.
    pub fn resolve_collision(&self, position: Position, radius: f32) -> Position {
        let resolved = self.collision_pass(position, radius);
        // Only a displacement can introduce another contact at a corner.
        if resolved.x == position.x && resolved.z == position.z {
            resolved
        } else {
            self.collision_pass(resolved, radius)
        }
    }

    /// Trace at chest height against the same rotated solids used for flight.
    pub fn line_of_sight(&self, from: Position, to: Position) -> bool {
        use bevy::prelude::{Quat, Vec3};
        let chest = |p: Position| Vec3::new(p.x, p.height() + 1., p.z);
        let origin = chest(from);
        let delta = chest(to) - origin;
        let Some(direction) = delta.try_normalize() else {
            return true;
        };
        let distance = delta.length();
        for i in 1..distance.ceil() as u32 {
            let p = origin + direction * i as f32;
            if p.y <= ground_height(p.x, p.z) {
                return false;
            }
        }
        for prop in &self.props {
            let reach = 6. * prop.scale.max(0.01);
            if prop.x < from.x.min(to.x) - reach
                || prop.x > from.x.max(to.x) + reach
                || prop.z < from.z.min(to.z) - reach
                || prop.z > from.z.max(to.z) + reach
            {
                continue;
            }
            let Some(footprint) = prop.footprint() else {
                continue;
            };
            let height = prop.height();
            let center = Vec3::new(prop.x, ground_height(prop.x, prop.z) + height * 0.5, prop.z);
            if Prop::collider(&footprint, height)
                .cast_ray(
                    center,
                    Quat::from_rotation_y(prop.yaw),
                    origin,
                    direction,
                    distance,
                    true,
                )
                .is_some()
            {
                return false;
            }
        }
        true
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
            let reach = 6. * prop.scale.max(0.01) + radius;
            if (position.x - prop.x).abs() > reach || (position.z - prop.z).abs() > reach {
                continue;
            }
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
                ..Default::default()
            };
            let resolved = footprint.push_out(local, radius);
            if (resolved.x - local.x).abs() > 1e-6 || (resolved.z - local.z).abs() > 1e-6 {
                // The expensive 3D contact query is only needed if the
                // horizontal projection could actually displace the player.
                if position.altitude > 0. && !prop.intersects(position, radius, &footprint) {
                    continue;
                }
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
    fn height(&self) -> f32 {
        self.scale.max(0.01)
            * match self.kind.as_str() {
                "tree" => 7.,
                "gate" => 5.,
                "pillar" | "statue" => 4.,
                "stall" => 3.,
                "well" => 1.5,
                _ => 2.,
            }
    }

    fn collider(footprint: &Footprint, height: f32) -> avian3d::collision::collider::Collider {
        use avian3d::collision::collider::Collider;
        match *footprint {
            Footprint::Circle { radius } => Collider::cylinder(radius, height),
            Footprint::Box {
                half_width,
                half_depth,
            } => Collider::cuboid(2. * half_width, height, 2. * half_depth),
        }
    }

    fn intersects(&self, player: Position, radius: f32, footprint: &Footprint) -> bool {
        use avian3d::collision::collider::{Collider, contact_query};
        use bevy::prelude::{Quat, Vec3};
        let height = self.height();
        let base = ground_height(self.x, self.z);
        if player.height() > base + height {
            return false;
        }
        let obstacle = Self::collider(footprint, height);
        let body = Collider::capsule(radius, 1.8 - 2. * radius);
        contact_query::intersection_test(
            &body,
            Vec3::new(player.x, player.height() + 0.9, player.z),
            Quat::IDENTITY,
            &obstacle,
            Vec3::new(self.x, base + height * 0.5, self.z),
            Quat::from_rotation_y(self.yaw),
        )
        .unwrap_or(true)
    }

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
                    Position {
                        x: minimum,
                        z: 0.0,
                        ..position
                    }
                } else {
                    let scale = minimum / distance;
                    Position {
                        x: position.x * scale,
                        z: position.z * scale,
                        ..position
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
                        ..position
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
                            ..position
                        }
                    } else {
                        Position {
                            x: position.x,
                            z: if position.z >= 0.0 {
                                half_depth + radius
                            } else {
                                -half_depth - radius
                            },
                            ..position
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

#[cfg(test)]
mod visibility_tests {
    use super::*;
    #[test]
    fn attacks_respect_rotated_walls_and_flight() {
        let mut world = WorldMap::solmar();
        world.props = vec![Prop {
            kind: "gate".into(),
            x: 0.,
            z: 0.,
            scale: 1.,
            yaw: std::f32::consts::FRAC_PI_2,
        }];
        let mut a = Position::new(-4., 3.);
        let mut b = Position::new(4., 3.);
        assert!(!world.line_of_sight(a, b));
        assert!(world.line_of_sight(a, Position::new(-2., 3.)));
        a.altitude = 9.;
        b.altitude = 9.;
        assert!(world.line_of_sight(a, b));
    }
}

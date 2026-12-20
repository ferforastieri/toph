use super::Position;
use bevy_ecs::prelude::Resource;

const LAYOUT: &str = include_str!("../../../../apps/game/client/solmar/layout.txt");
const RADIUS: f32 = 0.36;

struct Footprint {
    x: f32,
    y: f32,
    width: f32,
    depth: f32,
}

#[derive(Resource, Default)]
pub(super) struct Streets {
    quay: Option<Footprint>,
    solids: Vec<Footprint>,
}

impl Streets {
    pub fn for_world(id: &str) -> Self {
        let mut map = Self::default();
        if id != "solmar" {
            return map;
        }
        for line in LAYOUT
            .lines()
            .filter(|s| !s.is_empty() && !s.starts_with('#'))
        {
            let fields: Vec<_> = line.split_whitespace().collect();
            let value = |i: usize| fields[i].parse::<f32>().expect("invalid Solmar layout");
            let shape = Footprint {
                x: value(1),
                y: value(2),
                width: value(4),
                depth: value(5),
            };
            if fields[0] == "quay" {
                map.quay = Some(shape);
            } else {
                map.solids.push(shape);
            }
        }
        map
    }

    pub fn free(&self, x: f32, y: f32) -> bool {
        let Some(q) = &self.quay else {
            return true;
        };
        if (x - q.x).abs() > q.width - RADIUS || (y - q.y).abs() > q.depth - RADIUS {
            return false;
        }
        !self.solids.iter().any(|s| {
            let dx = (x - s.x).abs();
            let dy = (y - s.y).abs();
            if s.depth == 0.0 {
                dx * dx + dy * dy < (s.width + RADIUS).powi(2)
            } else {
                dx < s.width + RADIUS && dy < s.depth + RADIUS
            }
        })
    }

    pub fn advance(&self, p: &mut Position, dx: f32, dy: f32) {
        // Even at 1 Hz, never skip a post. Resolve axes separately to slide along walls.
        let steps = (dx.abs().max(dy.abs()) / RADIUS).ceil().max(1.0);
        for _ in 0..steps as usize {
            let x = p.x + dx / steps;
            if self.free(x, p.y) {
                p.x = x;
            }
            let y = p.y + dy / steps;
            if self.free(p.x, y) {
                p.y = y;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solmar_has_a_clear_spawn_and_solid_landmarks() {
        let streets = Streets::for_world("solmar");
        assert!(streets.free(0.0, 0.0));
        assert!(!streets.free(-18.0, -5.0));
        assert!(!streets.free(0.0, 68.0));
        let mut p = Position { x: 0.0, y: -17.0 };
        streets.advance(&mut p, 0.0, -6.0);
        assert!(p.y > -18.0 && p.y < -17.0);
        let mut p = Position { x: 2.0, y: 4.0 };
        streets.advance(&mut p, 6.0, 0.0);
        assert!(p.x < 5.4);
    }

    #[test]
    fn north_avenue_passes_between_towers_and_stops_at_the_quay() {
        let streets = Streets::for_world("solmar");
        let mut p = Position { x: 0.0, y: -32.0 };
        streets.advance(&mut p, 0.0, -11.0);
        assert!((p.y + 43.0).abs() < 0.01);
        assert!(!streets.free(10.0, p.y));
        streets.advance(&mut p, 0.0, -70.0);
        assert!(p.y < -91.0 && p.y > -92.0);
    }
}

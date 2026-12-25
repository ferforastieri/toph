use super::Position;
use bevy_ecs::prelude::Resource;
use std::collections::HashMap;

const LAYOUT: &str = include_str!("../../../../apps/game/client/assets/solmar/layout.txt");
const ATLAS: &str = include_str!("../../../../apps/game/client/atlas/world.txt");
const RADIUS: f32 = 0.36;

#[derive(Clone, Copy)]
struct Footprint {
    x: f32,
    y: f32,
    width: f32,
    depth: f32,
}

#[derive(Clone, Copy)]
struct Segment {
    start: Position,
    delta: Position,
    radius: f32,
}

impl Segment {
    fn contains(&self, x: f32, y: f32) -> bool {
        let (x, y) = (x - self.start.x, y - self.start.y);
        let d = self.delta;
        let t = ((x * d.x + y * d.y) / (d.x * d.x + d.y * d.y)).clamp(0., 1.);
        (x - d.x * t).powi(2) + (y - d.y * t).powi(2) <= (self.radius - RADIUS).powi(2)
    }
}

#[derive(Default)]
struct Cell {
    ground: Vec<Footprint>,
    solids: Vec<Footprint>,
    roads: Vec<Segment>,
}

#[derive(Resource, Default)]
pub(super) struct Streets {
    cells: HashMap<(i32, i32), Cell>,
}

fn index(v: f32) -> i32 {
    (v / 64.).floor() as i32
}

impl Streets {
    fn insert(&mut self, area: Footprint, add: impl Fn(&mut Cell)) {
        for x in index(area.x - area.width - RADIUS)..=index(area.x + area.width + RADIUS) {
            for y in index(area.y - area.depth - RADIUS)..=index(area.y + area.depth + RADIUS) {
                add(self.cells.entry((x, y)).or_default());
            }
        }
    }

    pub fn for_world(id: &str) -> Self {
        let mut map = Self::default();
        if id != "solmar" {
            return map;
        }
        let mut origin = Position::default();
        for line in LAYOUT
            .lines()
            .chain(ATLAS.lines())
            .filter(|s| !s.is_empty() && !s.starts_with('#'))
        {
            let fields: Vec<_> = line.split_whitespace().collect();
            let value = |i: usize| fields[i].parse::<f32>().expect("invalid Solmar layout");
            if fields[0] == "road" {
                let radius = value(3);
                for i in (4..fields.len() - 2).step_by(2) {
                    let start = Position {
                        x: value(i),
                        y: value(i + 1),
                    };
                    let delta = Position {
                        x: value(i + 2) - start.x,
                        y: value(i + 3) - start.y,
                    };
                    let segment = Segment {
                        start,
                        delta,
                        radius,
                    };
                    map.insert(
                        Footprint {
                            x: start.x + delta.x / 2.,
                            y: start.y + delta.y / 2.,
                            width: delta.x.abs() / 2. + radius,
                            depth: delta.y.abs() / 2. + radius,
                        },
                        |cell| cell.roads.push(segment),
                    );
                }
                continue;
            }
            let city = fields[0] == "city";
            if city {
                origin = Position {
                    x: value(2),
                    y: value(3),
                };
                if fields[1] == "solmar" {
                    continue; // Its quay is offset 12 m north of world origin.
                }
            }
            let shape = Footprint {
                x: origin.x + if city { 0. } else { value(1) },
                y: origin.y + if city { 0. } else { value(2) },
                width: value(4),
                depth: value(5),
            };
            if city || fields[0] == "quay" {
                map.insert(shape, |cell| cell.ground.push(shape));
            } else if value(6) > 0. {
                let area = Footprint {
                    depth: if shape.depth == 0. {
                        shape.width
                    } else {
                        shape.depth
                    },
                    ..shape
                };
                map.insert(area, |cell| cell.solids.push(shape));
            }
        }
        map
    }

    pub fn free(&self, x: f32, y: f32) -> bool {
        if self.cells.is_empty() {
            return true;
        }
        let Some(cell) = self.cells.get(&(index(x), index(y))) else {
            return false;
        };
        if !cell
            .ground
            .iter()
            .any(|q| (x - q.x).abs() <= q.width - RADIUS && (y - q.y).abs() <= q.depth - RADIUS)
            && !cell.roads.iter().any(|road| road.contains(x, y))
        {
            return false;
        }
        !cell.solids.iter().any(|s| {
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
        assert!(streets.free(0.0, 68.0));
        assert!(!streets.free(8.0, 68.0));
        let mut p = Position { x: 0.0, y: -17.0 };
        streets.advance(&mut p, 0.0, -6.0);
        assert!(p.y > -18.0 && p.y < -17.0);
        let mut p = Position { x: 2.0, y: 4.0 };
        streets.advance(&mut p, 6.0, 0.0);
        assert!(p.x < 5.4);
    }

    // Test actual movement between the town centre and its gates on a metre grid.
    fn reachable(map: &Streets, center: Position, goal: Position) -> bool {
        use std::collections::{HashSet, VecDeque};
        let mut seen = HashSet::new();
        let mut queue = VecDeque::from([center]);
        while let Some(p) = queue.pop_front() {
            if p == goal {
                return true;
            }
            for (x, y) in [(1., 0.), (-1., 0.), (0., 1.), (0., -1.)] {
                let next = Position {
                    x: p.x + x,
                    y: p.y + y,
                };
                if (next.x - center.x).abs() > 115.
                    || (next.y - center.y).abs() > 115.
                    || seen.contains(&(next.x as i32, next.y as i32))
                {
                    continue;
                }
                let mut here = p;
                map.advance(&mut here, x, y);
                if (here.x - next.x).hypot(here.y - next.y) < 0.01 {
                    seen.insert((next.x as i32, next.y as i32));
                    queue.push_back(next);
                }
            }
        }
        false
    }

    #[test]
    fn every_route_is_walkable_in_both_directions() {
        let map = Streets::for_world("solmar");
        let mut destinations = HashMap::<&str, Vec<&str>>::new();
        let mut centers = HashMap::new();
        for row in ATLAS.lines().filter(|line| line.starts_with("city ")) {
            let fields: Vec<_> = row.split_whitespace().collect();
            centers.insert(
                fields[1],
                Position {
                    x: fields[2].parse().unwrap(),
                    y: fields[3].parse().unwrap(),
                },
            );
        }
        let mut count = 0;
        for row in ATLAS.lines().filter(|line| line.starts_with("road ")) {
            let parts: Vec<_> = row.split_whitespace().collect();
            let (a, b) = (parts[1], parts[2]);
            destinations.entry(a).or_default().push(b);
            destinations.entry(b).or_default().push(a);
            let (points, rest) = parts[4..].as_chunks::<2>();
            assert!(rest.is_empty());
            let mut path: Vec<_> = points
                .iter()
                .map(|p| Position {
                    x: p[0].parse().unwrap(),
                    y: p[1].parse().unwrap(),
                })
                .collect();
            assert!(
                path.windows(2)
                    .map(|p| (p[0].x - p[1].x).hypot(p[0].y - p[1].y))
                    .sum::<f32>()
                    > 2200.
            );
            assert!(reachable(&map, centers[a], path[0]), "{a} exit to {b}");
            assert!(
                reachable(&map, centers[b], *path.last().unwrap()),
                "{b} exit to {a}"
            );
            for _ in 0..2 {
                let mut p = path[0];
                for target in &path[1..] {
                    let n = ((target.x - p.x).hypot(target.y - p.y) / super::super::MOVE_SPEED)
                        .ceil() as u32;
                    for left in (1..=n).rev() {
                        let dx = (target.x - p.x) / left as f32;
                        let dy = (target.y - p.y) / left as f32;
                        map.advance(&mut p, dx, dy);
                    }
                    assert!(
                        (target.x - p.x).hypot(target.y - p.y) < 0.02,
                        "{a}–{b}: {p:?} -> {target:?}"
                    );
                }
                path.reverse();
            }
            count += 1;
        }
        let mut stack = vec!["solmar"];
        let mut reached = std::collections::HashSet::new();
        while let Some(name) = stack.pop() {
            if reached.insert(name) {
                stack.extend(&destinations[name]);
            }
        }
        assert_eq!((reached.len(), count), (15, 21));
        assert!(!map.free(1000., 1000.));
        assert!(!map.free(-2321., -26.)); // Aurora amphitheatre
        assert!(map.free(0., -2643.)); // Serena suspension bridge
        assert!(!map.free(10., -2643.)); // Ravine
        assert!(!map.free(-2280., 2353.)); // Corsária harbour
        assert!(map.free(-2300., 2353.)); // Central pier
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

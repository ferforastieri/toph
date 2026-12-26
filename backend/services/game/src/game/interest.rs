use super::*;

// A player can target at most 40 metres away. Include two neighbouring
// cells in every direction so targets never disappear at a cell boundary.
const CELL: f32 = 20.;
const NEIGHBOURS: i32 = 2;

#[derive(Component, Clone, PartialEq, Eq)]
pub(super) struct Realm(pub String);

#[derive(Resource, Default)]
pub(super) struct Regions {
    realms: HashMap<String, Grid>,
    allocated: usize,
}

pub(super) struct Grid {
    radius: i32,
    rooms: Vec<RoomId>,
}

impl Regions {
    pub fn enter(
        &mut self,
        realm: &str,
        world: &WorldMap,
        allocator: &mut RoomAllocator,
        commands: &mut Commands,
    ) -> Option<&Grid> {
        if !self.realms.contains_key(realm) {
            let radius = (world.bounds_radius / CELL).ceil() as i32;
            let count = (2 * radius + 1).pow(2) as usize;
            // Lightyear room IDs are finite. Fail closed on capacity.
            if self.allocated + count > u16::MAX as usize {
                return None;
            }
            let grid = Grid {
                radius,
                rooms: (0..count).map(|_| allocator.allocate()).collect(),
            };
            self.allocated += count;
            spawn_world(commands, world, realm, &grid);
            self.realms.insert(realm.to_owned(), grid);
        }
        self.realms.get(realm)
    }
}

impl Grid {
    fn cell(&self, p: Position) -> (i32, i32) {
        let axis = |value: f32| ((value / CELL).floor() as i32).clamp(-self.radius, self.radius);
        (axis(p.x), axis(p.z))
    }

    fn id(&self, x: i32, z: i32) -> RoomId {
        self.rooms[((z + self.radius) * (2 * self.radius + 1) + x + self.radius) as usize]
    }

    pub fn location(&self, p: Position) -> Rooms {
        let (x, z) = self.cell(p);
        Rooms::single(self.id(x, z))
    }

    pub fn view(&self, p: Position) -> Rooms {
        let (x, z) = self.cell(p);
        let range = |a: i32| (a - NEIGHBOURS).max(-self.radius)..=(a + NEIGHBOURS).min(self.radius);
        Rooms::from(range(z).flat_map(|j| range(x).map(move |i| self.id(i, j))))
    }
}

pub(super) fn update_interest(
    mut commands: Commands,
    regions: Res<Regions>,
    players: Query<(Entity, &Position, &PlayerSession, &Rooms), Changed<Position>>,
) {
    for (entity, pos, session, rooms) in &players {
        let grid = &regions.realms[&session.realm];
        let (x, z) = grid.cell(*pos);
        if !rooms.contains_room(grid.id(x, z)) {
            commands.entity(entity).insert(grid.location(*pos));
            commands.entity(session.client).try_insert(grid.view(*pos));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn boundaries_keep_reachable_targets_and_hide_distant_cells() {
        let mut allocator = RoomAllocator::default();
        let grid = Grid {
            radius: 2,
            rooms: (0..25).map(|_| allocator.allocate()).collect(),
        };
        let visible = |x: f32, target: f32| {
            let view = grid.view(Position::new(x, 0.));
            grid.location(Position::new(target, 0.))
                .rooms()
                .all(|id| view.contains_room(id))
        };
        assert!(visible(-0.01, 0.01));
        assert!(visible(0., -40.));
        assert!(visible(-39., 1.));
        assert!(!visible(-39., 39.));
        assert!(!visible(39., -39.));
    }
}

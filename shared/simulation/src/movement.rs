use super::*;

pub const MOUNT_LEVEL: i32 = 10;
pub const FLIGHT_LEVEL: i32 = 20;
pub const MAX_ALTITUDE: f32 = 30.;

/// The server and prediction both use the replicated level, never a client claim.
pub fn apply_player_input(
    world: &WorldMap,
    position: &mut Position,
    input: &PlayerInput,
    level: i32,
) {
    let can_fly = level >= FLIGHT_LEVEL;
    if !can_fly {
        position.altitude = 0.;
    }
    position.mounted = level >= MOUNT_LEVEL && (input.mount || position.altitude > 0.);
    if can_fly && position.mounted && input.climb != 0 {
        let mut candidate = *position;
        candidate.altitude = (candidate.altitude
            + f32::from(input.climb.clamp(-1, 1)) * 5. * TICK_DELTA)
            .clamp(0., MAX_ALTITUDE);
        // Reject descent into structures. Keep horizontal control for landing.
        let resolved = world.resolve_collision(candidate, PLAYER_RADIUS);
        if (candidate.x - resolved.x).hypot(candidate.z - resolved.z) < 1e-4 {
            *position = candidate;
        }
    }
    let x = f32::from(input.x.clamp(-1, 1));
    let z = f32::from(input.z.clamp(-1, 1));
    if x == 0. && z == 0. {
        return;
    }
    let speed = if position.mounted {
        9.
    } else if input.sprint {
        SPRINT_SPEED
    } else {
        WALK_SPEED
    };
    let step = speed * TICK_DELTA / x.hypot(z);
    let next = Position {
        x: position.x + x * step,
        z: position.z + z * step,
        ..*position
    };
    *position = world.resolve_collision(next, PLAYER_RADIUS);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mount_and_flight_are_level_gated_and_capped() {
        let world = WorldMap::solmar();
        let mut p = world.spawn();
        let mut input = PlayerInput {
            mount: true,
            climb: 127,
            ..default()
        };
        apply_player_input(&world, &mut p, &input, 9);
        assert!(!p.mounted);
        apply_player_input(&world, &mut p, &input, 10);
        assert!(p.mounted);
        assert_eq!(p.altitude, 0.);
        for _ in 0..450 {
            apply_player_input(&world, &mut p, &input, 20);
        }
        assert_eq!(p.altitude, MAX_ALTITUDE);
        assert_eq!(p.distance(world.spawn()), MAX_ALTITUDE);
        input.climb = -1;
        input.mount = false;
        for _ in 0..450 {
            apply_player_input(&world, &mut p, &input, 20);
        }
        assert_eq!(p.altitude, 0.);
        assert!(!p.mounted);
    }
    #[test]
    fn can_overfly_well_but_cannot_land_inside_it() {
        let world = WorldMap::solmar();
        let mut p = Position {
            altitude: 3.,
            mounted: true,
            ..default()
        };
        let input = PlayerInput {
            climb: -1,
            ..default()
        };
        for _ in 0..90 {
            apply_player_input(&world, &mut p, &input, 20);
        }
        assert!(p.altitude > 1.);
        assert_eq!((p.x, p.z), (0., 0.));
    }
}

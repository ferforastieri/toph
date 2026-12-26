//! Exercise the server's actual FixedUpdate schedule without network or disk.
//! Use tests/multiplayer.rs for end-to-end measurements including those costs.
use super::*;
use lightyear::webtransport::prelude::Identity;
use std::time::Instant;
use toph_persistence::SurrealConfig;

#[test]
#[ignore = "manual server simulation load test"]
fn fixed_step_load() {
    if let Ok(value) = std::env::var("TOPH_LOAD_REALMS") {
        let count = value.parse().expect("TOPH_LOAD_REALMS must be an integer");
        assert!((1..=10).contains(&count));
        measure(count, 500);
    } else {
        for realms in [1, 10] {
            measure(realms, 500);
        }
    }
}

fn measure(realms: usize, per_realm: usize) {
    let surreal = SurrealConfig::memory();
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let store = runtime.block_on(Store::connect(&surreal)).unwrap();
    let config = GameConfig::test(surreal, 0, 0, Identity::self_signed(["localhost"]).unwrap());
    let (tx, mut rx) = tokio_mpsc::channel(32);
    let mut app = build_app(Arc::new(config), store, tx, runtime.handle().clone()).unwrap();
    app.finish();
    app.cleanup();
    let world = app.world_mut();
    let resources = world.resource::<ServerResources>().clone();
    let mut regions = Regions::default();
    let mut allocator = RoomAllocator::default();
    {
        let mut commands = world.commands();
        for shard in 0..realms {
            let realm = format!("realm-{shard}");
            let grid = regions
                .enter(&realm, &resources.world, &mut allocator, &mut commands)
                .unwrap();
            for i in 0..per_realm {
                let id = shard * per_realm + i;
                let angle = std::f32::consts::TAU * i as f32 / per_realm as f32;
                let radius = 17. + (i % 15) as f32;
                let class = toph_game_data::CLASS_IDS[i % toph_game_data::CLASS_IDS.len()];
                let character = LoadedCharacter {
                    lease: format!("lease-{id}"),
                    leased_at: Instant::now(),
                    account_id: id as i64,
                    realm: realm.clone(),
                    character_id: id.to_string(),
                    name: format!("Player{id}"),
                    archetype: class.into(),
                    progress: Progress {
                        level: 20,
                        xp: 0,
                        hp_percent: 100,
                        mana_percent: 100,
                        crystals: 0,
                        potions: 5,
                    },
                    charm: false,
                    clan: String::new(),
                    position: Position::new(angle.cos() * radius, angle.sin() * radius),
                    stats: Stats::initial(class),
                };
                let client = commands.spawn(grid.view(character.position)).id();
                spawn_player(
                    &mut commands,
                    &resources,
                    &character,
                    grid,
                    client,
                    PeerId::Local(id as u64),
                    0,
                );
            }
        }
    }
    world.flush();
    world.insert_resource(regions);
    let count = realms * per_realm;
    let players: Vec<_> = world
        .query_filtered::<Entity, With<PlayerSession>>()
        .iter(world)
        .collect();
    assert_eq!(players.len(), count);
    for (i, id) in players.into_iter().enumerate() {
        world.entity_mut(id).insert(ActionState(PlayerInput {
            x: if i % 2 == 0 { 1 } else { -1 },
            mount: i % 3 == 0,
            climb: i8::from(i % 3 == 0),
            attack: i % 23 == 0,
            ..default()
        }));
    }
    let mut times = Vec::new();
    let mut checkpoints = 0;
    // Pace workers at the actual server rate, including catch-up after a late tick.
    let epoch = Instant::now();
    for frame in 1..=300 {
        let due = Duration::from_secs_f64(f64::from(frame - 1) / f64::from(TICK_HZ));
        std::thread::sleep(due.saturating_sub(epoch.elapsed()));
        if frame % 60 == 0 {
            for mut input in world
                .query::<&mut ActionState<PlayerInput>>()
                .iter_mut(world)
            {
                input.0.x *= -1;
            }
        }
        world.resource_mut::<LocalTimeline>().apply_delta(1);
        let start = Instant::now();
        world.run_schedule(FixedUpdate);
        times.push(start.elapsed().as_micros());
        while let Ok(snapshot) = rx.try_recv() {
            assert_eq!(snapshot.players.len(), per_realm);
            assert_eq!(snapshot.changes.len(), per_realm);
            checkpoints += snapshot.players.len();
            snapshot.confirmed.send(vec![]).unwrap();
        }
    }
    assert_eq!(checkpoints, count * 5);
    assert!(
        world
            .query_filtered::<&Position, With<PlayerSession>>()
            .iter(world)
            .any(|p| p.altitude > 0.)
    );
    let wall_ms = epoch.elapsed().as_millis();
    times.sort_unstable();
    let late = times
        .iter()
        .filter(|t| **t > 1_000_000 / u128::from(TICK_HZ))
        .count();
    println!(
        "actors={count} realms={realms} steps=300 wall_ms={wall_ms} checkpoints={checkpoints} p50_us={} p95_us={} p99_us={} max_us={} late={late}",
        times[149], times[284], times[296], times[299]
    );
}

use super::*;

pub(super) fn spawn_world(commands: &mut Commands, world: &WorldMap, realm: &str, grid: &Grid) {
    for (index, mob) in world.mobs.iter().enumerate() {
        commands.spawn((
            Realm(realm.into()),
            grid.location(Position::new(mob.x, mob.z)),
            Position::new(mob.x, mob.z),
            MobInfo {
                kind: MobKind::Sombra,
                level: MOB_LEVEL,
            },
            MobHealth {
                hp: MOB_MAX_HP,
                max_hp: MOB_MAX_HP,
                alive: true,
            },
            MobRuntime {
                index: index as u32,
                next_hit_tick: 0,
                respawn_tick: 0,
                target: None,
            },
            Replicate::to_clients(NetworkTarget::All),
        ));
    }
    for (index, node) in world.nodes.iter().enumerate() {
        let kind = if node.kind == "cristal" {
            NodeKind::Crystal
        } else {
            NodeKind::Herb
        };
        commands.spawn((
            Realm(realm.into()),
            grid.location(Position::new(node.x, node.z)),
            Position::new(node.x, node.z),
            NodeInfo {
                index: index as u32,
                kind,
            },
            NodeReady(true),
            NodeRuntime { respawn_tick: 0 },
            Replicate::to_clients(NetworkTarget::All),
        ));
    }
}

pub(super) fn tick_timers(
    mut commands: Commands,
    timeline: Res<LocalTimeline>,
    mut players: Query<(&mut PlayerVitals, &mut PlayerAction, &mut PlayerSession)>,
    mut mobs: Query<(&mut MobHealth, &mut MobRuntime), Without<PlayerSession>>,
    mut nodes: Query<(&mut NodeReady, &mut NodeRuntime)>,
    loot: Query<(Entity, &LootRuntime)>,
    mut senders: Query<&mut MessageSender<GameEvent>, With<ClientOf>>,
) {
    let tick = now_tick(&timeline);
    let hz = TICK_HZ as u64;
    for (mut vitals, mut action, mut session) in &mut players {
        if action.kind != ActionKind::None && tick >= session.action_until_tick {
            action.kind = ActionKind::None;
        }
        if !vitals.alive {
            if tick >= session.recover_tick {
                vitals.hp = vitals.max_hp;
                vitals.mana = vitals.max_mana;
                vitals.alive = true;
                session.next_regen_tick = tick + hz;
                notify(
                    &mut senders,
                    session.client,
                    "Você está de pé",
                    NoticeTone::Info,
                );
            }
            continue;
        }
        if tick >= session.next_regen_tick {
            session.next_regen_tick = tick + hz;
            let stats = session.base_stats.at_level(i64::from(vitals.level));
            vitals.mana = (vitals.mana + stats.mana_regen as i32).min(vitals.max_mana);
            vitals.hp = (vitals.hp + stats.hp_regen as i32).min(vitals.max_hp);
        }
    }
    for (mut health, mut runtime) in &mut mobs {
        if !health.alive && tick >= runtime.respawn_tick {
            health.hp = health.max_hp;
            health.alive = true;
            runtime.target = None;
            runtime.next_hit_tick = 0;
        }
    }
    for (mut ready, runtime) in &mut nodes {
        if !ready.0 && tick >= runtime.respawn_tick {
            ready.0 = true;
        }
    }
    for (entity, runtime) in &loot {
        if tick >= runtime.expires_tick {
            commands.entity(entity).despawn();
        }
    }
}

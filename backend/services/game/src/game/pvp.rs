use super::*;
use std::collections::{HashSet, VecDeque};

const MAX_REWIND: usize = 9; // 150 ms at 60 Hz
const PLAZA_RADIUS: f32 = 14.;

#[derive(Component, Default)]
pub(super) struct Combatant {
    positions: VecDeque<Position>,
    attackers: HashSet<Entity>,
}

impl Combatant {
    fn position_at(&self, age: usize) -> Option<Position> {
        self.positions.get(age.min(MAX_REWIND)).copied()
    }

    fn can_target(&self, hostile: bool, other: Entity) -> bool {
        hostile || self.attackers.contains(&other)
    }
}

fn protected(p: Position) -> bool {
    p.x.hypot(p.z) <= PLAZA_RADIUS
}

// Test the whole projected segment. Flight cannot bypass sanctuary.
fn allowed_path(a: Position, b: Position) -> bool {
    let dx = b.x - a.x;
    let dz = b.z - a.z;
    let len = dx * dx + dz * dz;
    let t = if len > 0. {
        (-(a.x * dx + a.z * dz) / len).clamp(0., 1.)
    } else {
        0.
    };
    !protected(Position::new(a.x + t * dx, a.z + t * dz))
}

fn rewind(rtt: Duration) -> usize {
    ((rtt.as_secs_f32() * 0.5 * TICK_HZ as f32).round() as usize).min(MAX_REWIND)
}

pub(super) fn track(mut players: Query<(Entity, &Position, &PlayerVitals, &mut Combatant)>) {
    let mut active = HashSet::new();
    for (id, pos, vitals, mut fighter) in &mut players {
        if !vitals.alive || protected(*pos) {
            fighter.attackers.clear();
            fighter.positions.clear();
            continue;
        }
        active.insert(id);
        fighter.positions.truncate(MAX_REWIND);
        fighter.positions.push_front(*pos);
    }
    for (_, _, _, mut fighter) in &mut players {
        fighter.attackers.retain(|id| active.contains(id));
    }
}

#[allow(clippy::type_complexity)]
pub(super) fn resolve(
    resources: Res<ServerResources>,
    timeline: Res<LocalTimeline>,
    pings: Query<&PingManager, With<ClientOf>>,
    mut players: Query<(
        Entity,
        &Position,
        &mut PlayerVitals,
        &mut PlayerAction,
        &mut PlayerSession,
        &mut Combatant,
        &ActionState<PlayerInput>,
    )>,
    mut senders: Query<&mut MessageSender<GameEvent>, With<ClientOf>>,
) {
    let tick = now_tick(&timeline);
    let attacks: Vec<_> = players
        .iter()
        .filter(|(_, _, v, _, s, _, i)| i.0.pvp && v.alive && tick >= s.next_attack_tick)
        .map(|(id, ..)| id)
        .collect();
    for id in attacks {
        let Ok((_, pos, vitals, _, session, fighter, input)) = players.get(id) else {
            continue;
        };
        if !vitals.alive || tick < session.next_attack_tick {
            continue;
        }
        let client = session.client;
        if protected(*pos) {
            notify(&mut senders, client, "Área protegida", NoticeTone::Info);
            continue;
        }
        let stats = session.combat_stats(vitals.level, tick);
        let skill = input.0.skill && !abilities::is_support(session.skill);
        let age = pings.get(client).map_or(0, |p| rewind(p.rtt()));
        let target = combat::nearest(
            *pos,
            stats.range as f32,
            players.iter().filter_map(|(other, now, hp, _, s, c, _)| {
                if id == other
                    || !hp.alive
                    || s.realm != session.realm
                    || !fighter.can_target(input.0.hostile, other)
                    || !allowed_path(*pos, *now)
                {
                    return None;
                }
                let then = c.position_at(age).unwrap_or(*now);
                (pos.distance(then) <= stats.range as f32
                    && allowed_path(*pos, then)
                    && resources.world.line_of_sight(*pos, then)
                    && resources.world.line_of_sight(*pos, *now))
                .then_some((other, then))
            }),
        );
        let Some(target) = target else {
            notify(
                &mut senders,
                client,
                "Nenhum alvo de PvP permitido ao alcance",
                NoticeTone::Info,
            );
            continue;
        };
        let Ok(
            [
                (_, _, mut own_hp, mut action, mut source, _, _),
                (_, _, mut hp, mut reaction, mut opponent, mut victim, _),
            ],
        ) = players.get_many_mut([id, target])
        else {
            continue;
        };
        if skill && !source.spend_skill(tick, &mut own_hp, &stats) {
            notify(
                &mut senders,
                client,
                "Aguarde a recarga ou recupere mana",
                NoticeTone::Info,
            );
            continue;
        }
        victim.attackers.insert(id);
        source.next_attack_tick =
            tick + (stats.interval_ms.max(1) as u64 * u64::from(TICK_HZ)).div_ceil(1000);
        set_action(
            &mut action,
            &mut source,
            if skill {
                ActionKind::Skill
            } else {
                ActionKind::Attack
            },
            tick,
        );
        let defense = opponent.combat_stats(hp.level, tick);
        if !roll(stats.accuracy - defense.evasion) {
            notify(&mut senders, client, "Errou", NoticeTone::Combat);
            notify(&mut senders, opponent.client, "Esquiva", NoticeTone::Combat);
            continue;
        }
        let crit = if roll(stats.crit - defense.crit_evasion) {
            (stats.crit_damage - defense.crit_reduction).max(0)
        } else {
            0
        };
        let damage = combat::duel_damage(&stats, &defense, skill.then_some(source.skill), crit);
        if skill {
            abilities::on_hit(
                source.skill,
                &mut own_hp,
                damage.min(hp.hp),
                &mut opponent.next_attack_tick,
                tick,
            );
            notify(&mut senders, client, source.skill.name, NoticeTone::Combat);
        }
        hp.hp = (hp.hp - damage).max(0);
        hp.alive = hp.hp > 0;
        opponent.next_regen_tick = tick + 5 * u64::from(TICK_HZ);
        let kind = if hp.alive {
            ActionKind::Hit
        } else {
            opponent.recover_tick = tick + PLAYER_RESPAWN_SECS * u64::from(TICK_HZ);
            ActionKind::Die
        };
        set_action(&mut reaction, &mut opponent, kind, tick);
        notify(
            &mut senders,
            client,
            format!("PvP +{damage} de dano"),
            NoticeTone::Combat,
        );
        notify(
            &mut senders,
            opponent.client,
            format!("PvP -{damage} PV"),
            NoticeTone::Combat,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crossing_the_plaza_is_prohibited_at_any_altitude() {
        let high = Position {
            altitude: 30.,
            x: -16.,
            ..default()
        };
        assert!(!allowed_path(high, Position::new(16., 0.)));
        assert!(!allowed_path(high, Position::new(-14., 0.)));
        assert!(allowed_path(high, Position::new(-16., 3.)));
    }
    #[test]
    fn peaceful_players_only_retaliate_against_the_attacker() {
        let mut fighter = Combatant::default();
        let a = Entity::from_bits(1);
        let b = Entity::from_bits(2);
        assert!(fighter.can_target(true, a));
        assert!(!fighter.can_target(false, a));
        fighter.attackers.insert(a);
        assert!(fighter.can_target(false, a));
        assert!(!fighter.can_target(false, b));
        assert_eq!(rewind(Duration::from_secs(10)), 9);
        assert_eq!(rewind(Duration::from_millis(100)), 3);
    }
}

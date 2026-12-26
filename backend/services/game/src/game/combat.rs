use toph_game_data::balance::Stats;
use toph_simulation::Position;

pub(super) fn nearest<T>(
    origin: Position,
    range: f32,
    candidates: impl Iterator<Item = (T, Position)>,
) -> Option<T> {
    candidates
        .map(|(id, position)| (id, origin.distance(position)))
        .filter(|(_, distance)| *distance <= range)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(id, _)| id)
}

pub(super) fn player_damage(stats: &Stats, skill: bool, critical: bool) -> i32 {
    let power = if skill {
        stats.magic_attack
    } else {
        stats.physical_attack
    };
    let bonus =
        100 + stats.damage_boost + stats.monster_boost + if skill { stats.skill_boost } else { 0 };
    let multiplier = if critical {
        100 + stats.crit_damage
    } else {
        100
    };
    (power * bonus * multiplier / 10000).max(1) as i32
}

pub(super) fn mob_damage(stats: &Stats, level: u32, critical: bool) -> i32 {
    let mut damage = 24 + i64::from(level) * 4;
    if critical {
        damage = damage * (150 - stats.crit_reduction).max(100) / 100;
    }
    damage = damage * 100 / (100 + stats.physical_defense);
    damage = damage * (100 - stats.monster_reduction) * (100 - stats.damage_reduction) / 10000;
    damage.max(1) as i32
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nearest_includes_boundary_and_ignores_invalid_positions() {
        let origin = Position::default();
        let candidates = [
            (1, Position::new(f32::NAN, 0.)),
            (2, Position::new(3., 4.)),
            (3, Position::new(6., 0.)),
        ];
        assert_eq!(nearest(origin, 5., candidates.into_iter()), Some(2));
        assert_eq!(nearest(origin, 4., candidates.into_iter()), None);
    }

    #[test]
    fn skill_and_critical_bonus_apply_once() {
        let stats = Stats {
            physical_attack: 20,
            magic_attack: 40,
            damage_boost: 0,
            monster_boost: 0,
            skill_boost: 50,
            crit_damage: 50,
            ..Stats::default()
        };
        assert_eq!(player_damage(&stats, false, false), 20);
        assert_eq!(player_damage(&stats, false, true), 30);
        assert_eq!(player_damage(&stats, true, true), 90);
    }
}

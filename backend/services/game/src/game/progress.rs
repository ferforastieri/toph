use super::*;

pub(super) fn progress_from(vitals: &PlayerVitals, private: &PlayerProgress) -> Progress {
    let max_hp = i64::from(vitals.max_hp.max(1));
    let max_mana = i64::from(vitals.max_mana.max(1));
    Progress {
        level: i64::from(vitals.level),
        hp_percent: if vitals.hp <= 0 {
            0
        } else {
            ((i64::from(vitals.hp) * 100 + max_hp - 1) / max_hp).clamp(0, 100)
        },
        mana_percent: if vitals.max_mana <= 0 {
            0
        } else {
            ((i64::from(vitals.mana) * 100 + max_mana - 1) / max_mana).clamp(0, 100)
        },
        xp: private.xp,
        crystals: private.crystals,
        potions: private.potions,
    }
}

pub(super) fn add_rewards(
    vitals: &mut PlayerVitals,
    private: &mut PlayerProgress,
    base_stats: Stats,
    xp: i64,
    crystals: i64,
    potions: i64,
) -> Option<i32> {
    private.crystals += crystals;
    private.potions += potions;
    private.xp += xp;
    let mut leveled = None;
    while vitals.level < MAX_LEVEL && private.xp >= xp_threshold(vitals.level) {
        private.xp -= xp_threshold(vitals.level);
        vitals.level += 1;
        leveled = Some(vitals.level);
    }
    if vitals.level >= MAX_LEVEL {
        private.xp = 0;
    }
    if let Some(level) = leveled {
        let stats = base_stats.at_level(i64::from(level));
        let new_max_hp = stats.max_hp.clamp(1, i64::from(i32::MAX)) as i32;
        let new_max_mana = stats.max_mana.clamp(1, i64::from(i32::MAX)) as i32;
        let hp_gain = (new_max_hp - vitals.max_hp).max(0);
        let mana_gain = (new_max_mana - vitals.max_mana).max(0);
        vitals.max_hp = new_max_hp;
        vitals.max_mana = new_max_mana;
        vitals.hp = (vitals.hp + hp_gain).min(new_max_hp);
        vitals.mana = (vitals.mana + mana_gain).min(new_max_mana);
    }
    private.xp_next = xp_threshold(vitals.level);
    leveled
}

pub(super) fn xp_threshold(level: i32) -> i64 {
    if level >= MAX_LEVEL {
        0
    } else {
        100 * i64::from(level)
    }
}

pub(super) fn send_private_progress(
    players: Query<(&PlayerSession, &PlayerProgress), Changed<PlayerProgress>>,
    mut senders: Query<&mut MessageSender<GameEvent>, With<ClientOf>>,
) {
    for (session, progress) in &players {
        if let Ok(mut sender) = senders.get_mut(session.client) {
            sender.send::<GameChannel>(GameEvent::Progress {
                character_id: session.character_id.clone(),
                progress: *progress,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reaching_cap_preserves_currency_and_stops_xp() {
        let mut vitals = PlayerVitals {
            level: MAX_LEVEL - 1,
            hp: 100,
            max_hp: 100,
            mana: 20,
            max_mana: 20,
            alive: true,
        };
        let mut progress = PlayerProgress {
            crystals: 4,
            potions: 1,
            ..Default::default()
        };
        let xp = xp_threshold(vitals.level);
        assert_eq!(
            add_rewards(&mut vitals, &mut progress, Stats::default(), xp + 1, 2, 1),
            Some(MAX_LEVEL)
        );
        assert_eq!(progress.xp_next, 0);
        let saved = progress_from(&vitals, &progress);
        assert_eq!((saved.xp, saved.crystals, saved.potions), (0, 6, 2));
    }
}

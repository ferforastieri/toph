use super::*;

pub(super) const CHARM_DEFENSE: i64 = 5;

pub(super) fn potion_heal(max_hp: i32) -> i32 {
    (max_hp / 3).max(1)
}

impl LootRuntime {
    fn can_collect(&self, character_id: &str, tick: u64) -> bool {
        self.owner == character_id && tick < self.expires_tick
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn use_items(
    orders: Res<town::Orders>,
    mut commands: Commands,
    timeline: Res<LocalTimeline>,
    mut players: Query<
        (
            &Position,
            &mut PlayerVitals,
            &mut PlayerProgress,
            &mut PlayerAction,
            &mut PlayerSession,
            &ActionState<PlayerInput>,
        ),
        Without<MobHealth>,
    >,
    mut nodes: Query<(
        &Position,
        &mut NodeReady,
        &mut NodeRuntime,
        &NodeInfo,
        &Realm,
    )>,
    loot: Query<(Entity, &Position, &LootInfo, &LootRuntime, &Realm)>,
    mut senders: Query<&mut MessageSender<GameEvent>, With<ClientOf>>,
) {
    let tick = now_tick(&timeline);
    let hz = TICK_HZ as u64;
    for (position, mut vitals, mut private, mut action, mut session, inputs) in &mut players {
        if orders.busy(&session.character_id)
            || !vitals.alive
            || inputs.0.pvp
            || inputs.0.attack
            || inputs.0.skill
        {
            continue;
        }
        let input = &inputs.0;
        let client = session.client;
        if input.interact {
            let nearest_loot = combat::nearest(
                *position,
                LOOT_PICKUP_RANGE,
                loot.iter()
                    .filter(|(_, _, _, drop, realm)| {
                        realm.0 == session.realm && drop.can_collect(&session.character_id, tick)
                    })
                    .map(|(id, pos, ..)| (id, *pos)),
            );
            if let Some(loot_entity) = nearest_loot {
                let Ok((_, _, info, _, _)) = loot.get(loot_entity) else {
                    continue;
                };
                let info = *info;
                commands.entity(loot_entity).despawn();
                set_action(&mut action, &mut session, ActionKind::Collect, tick);
                if let Some(level) = add_rewards(
                    &mut vitals,
                    &mut private,
                    session.base_stats,
                    info.xp,
                    info.crystals,
                    info.potions,
                ) {
                    notify(
                        &mut senders,
                        client,
                        format!("Nível {level}!"),
                        NoticeTone::Loot,
                    );
                }
                notify(
                    &mut senders,
                    client,
                    format!(
                        "+{} XP, +{} cristais, +{} poções",
                        info.xp, info.crystals, info.potions
                    ),
                    NoticeTone::Loot,
                );
                continue;
            }
            let mut harvested = None;
            for (node_position, mut ready, mut runtime, info, realm) in &mut nodes {
                if realm.0 == session.realm
                    && ready.0
                    && position.distance(*node_position) <= NODE_INTERACT_RANGE
                {
                    ready.0 = false;
                    runtime.respawn_tick = tick + NODE_RESPAWN_SECS * hz;
                    harvested = Some(info.clone());
                    break;
                }
            }
            if let Some(info) = harvested {
                let (xp, crystals, potions, label) = match info.kind {
                    NodeKind::Crystal => (15, 2, 0, "2 cristais"),
                    NodeKind::Herb => (10, 0, 1, "1 poção"),
                };
                set_action(&mut action, &mut session, ActionKind::Collect, tick);
                if let Some(level) = add_rewards(
                    &mut vitals,
                    &mut private,
                    session.base_stats,
                    xp,
                    crystals,
                    potions,
                ) {
                    notify(
                        &mut senders,
                        client,
                        format!("Nível {level}!"),
                        NoticeTone::Loot,
                    );
                }
                notify(
                    &mut senders,
                    client,
                    format!("Coletou {label} (+{xp} XP)"),
                    NoticeTone::Loot,
                );
            }
            continue;
        }

        if input.drink && private.potions > 0 && vitals.hp < vitals.max_hp {
            private.potions -= 1;
            vitals.hp = vitals
                .hp
                .saturating_add(potion_heal(vitals.max_hp))
                .min(vitals.max_hp);
            set_action(&mut action, &mut session, ActionKind::Drink, tick);
            notify(&mut senders, client, "Poção usada", NoticeTone::Loot);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn loot_is_personal_until_expiry() {
        let drop = LootRuntime {
            owner: "a".into(),
            expires_tick: 45,
        };
        assert!(drop.can_collect("a", 44));
        assert!(!drop.can_collect("a", 45));
        assert!(!drop.can_collect("b", 44));
    }
}

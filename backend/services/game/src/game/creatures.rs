use super::*;

#[allow(clippy::type_complexity)]
pub(super) fn tick_mobs(
    resources: Res<ServerResources>,
    timeline: Res<LocalTimeline>,
    mut mobs: Query<
        (&Position, &mut MobHealth, &mut MobRuntime, &MobInfo, &Realm),
        Without<PlayerSession>,
    >,
    mut players: Query<
        (
            &Position,
            &mut PlayerVitals,
            &mut PlayerAction,
            &mut PlayerSession,
        ),
        Without<MobInfo>,
    >,
    mut senders: Query<&mut MessageSender<GameEvent>, With<ClientOf>>,
) {
    let tick = now_tick(&timeline);
    let hz = TICK_HZ as u64;
    for (mob_position, mob_health, mut runtime, mob_info, realm) in &mut mobs {
        if !mob_health.alive {
            continue;
        }
        let Some(target) = runtime.target else {
            continue;
        };
        let Ok((player_position, mut vitals, mut action, mut session)) = players.get_mut(target)
        else {
            runtime.target = None;
            continue;
        };
        if realm.0 != session.realm
            || !vitals.alive
            || player_position.distance(*mob_position) > MOB_ATTACK_RANGE
        {
            runtime.target = None;
            continue;
        }
        if tick < runtime.next_hit_tick {
            continue;
        }
        runtime.next_hit_tick = tick + MOB_ATTACK_INTERVAL_TICKS;
        if !resources
            .world
            .line_of_sight(*mob_position, *player_position)
        {
            continue;
        }
        let stats = session.combat_stats(vitals.level, tick);
        if roll(stats.evasion) {
            notify(&mut senders, session.client, "Esquiva", NoticeTone::Combat);
            continue;
        }
        let damage = combat::mob_damage(&stats, mob_info.level, roll(15 - stats.crit_evasion));
        vitals.hp = (vitals.hp - damage).max(0);
        if vitals.hp == 0 {
            vitals.alive = false;
            session.recover_tick = tick + PLAYER_RESPAWN_SECS * hz;
            runtime.target = None;
            set_action(&mut action, &mut session, ActionKind::Die, tick);
            notify(&mut senders, session.client, "Você caiu", NoticeTone::Error);
        } else {
            set_action(&mut action, &mut session, ActionKind::Hit, tick);
            notify(
                &mut senders,
                session.client,
                format!("-{damage}"),
                NoticeTone::Combat,
            );
        }
    }
}

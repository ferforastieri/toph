use super::*;

pub(super) fn set_action(
    action: &mut PlayerAction,
    session: &mut PlayerSession,
    kind: ActionKind,
    tick: u64,
) {
    action.kind = kind;
    session.action_seq = session.action_seq.wrapping_add(1);
    action.seq = session.action_seq;
    session.action_until_tick = tick + PLAYER_ACTION_ANIMATION_TICKS;
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn attack(
    mut commands: Commands,
    resources: Res<ServerResources>,
    timeline: Res<LocalTimeline>,
    mut players: Query<
        (
            Entity,
            &Position,
            &mut PlayerVitals,
            &mut PlayerAction,
            &mut PlayerSession,
            &ActionState<PlayerInput>,
        ),
        Without<MobHealth>,
    >,
    mut mobs: Query<
        (
            Entity,
            &Position,
            &mut MobHealth,
            &mut MobRuntime,
            &MobInfo,
            &Realm,
        ),
        Without<PlayerSession>,
    >,
    mut senders: Query<&mut MessageSender<GameEvent>, With<ClientOf>>,
) {
    let tick = now_tick(&timeline);
    let hz = TICK_HZ as u64;
    for (player_entity, position, mut vitals, mut action, mut session, inputs) in &mut players {
        if !vitals.alive || inputs.0.pvp {
            continue;
        }
        let input = &inputs.0;
        if input.attack || input.skill {
            if tick < session.next_attack_tick {
                continue;
            }
            let stats = session.combat_stats(vitals.level, tick);
            let client = session.client;
            let skill = input.skill;
            if skill && abilities::is_support(session.skill) {
                continue;
            }
            if skill && (tick < session.next_skill || i64::from(vitals.mana) < stats.mana_cost) {
                notify(
                    &mut senders,
                    client,
                    "Aguarde a recarga ou recupere mana",
                    NoticeTone::Error,
                );
                continue;
            }
            let best = combat::nearest(
                *position,
                stats.range as f32,
                mobs.iter()
                    .filter(|(_, pos, health, _, _, realm)| {
                        health.alive
                            && realm.0 == session.realm
                            && position.distance(**pos) <= stats.range as f32
                            && resources.world.line_of_sight(*position, **pos)
                    })
                    .map(|(id, pos, ..)| (id, *pos)),
            );
            let Some(mob_entity) = best else {
                notify(&mut senders, client, "Sem alvo por perto", NoticeTone::Info);
                continue;
            };
            let Ok((_, mob_position, mut mob_health, mut runtime, mob_info, _)) =
                mobs.get_mut(mob_entity)
            else {
                continue;
            };
            if skill {
                session.spend_skill(tick, &mut vitals, &stats);
            }
            let interval = (stats.interval_ms.max(1) as u64 * hz).div_ceil(1000).max(1);
            session.next_attack_tick = tick + interval;
            set_action(
                &mut action,
                &mut session,
                if skill {
                    ActionKind::Skill
                } else {
                    ActionKind::Attack
                },
                tick,
            );
            if runtime.target.is_none() {
                runtime.next_hit_tick = tick + hz;
            }
            runtime.target = Some(player_entity);
            if !roll(stats.accuracy - 5) {
                notify(&mut senders, client, "Errou", NoticeTone::Combat);
                continue;
            }
            let critical = roll(stats.crit);
            let mut tuned = stats;
            if skill && session.skill.physical {
                tuned.magic_attack = stats.physical_attack;
            }
            let mut damage = combat::player_damage(&tuned, skill, critical);
            if skill {
                damage = (i64::from(damage) * session.skill.power / 100)
                    .clamp(1, i64::from(i32::MAX)) as i32;
                abilities::on_hit(
                    session.skill,
                    &mut vitals,
                    damage.min(mob_health.hp),
                    &mut runtime.next_hit_tick,
                    tick,
                );
                notify(&mut senders, client, session.skill.name, NoticeTone::Combat);
            }
            mob_health.hp = (mob_health.hp - damage).max(0);
            notify(
                &mut senders,
                client,
                format!("{}{}", if critical { "✦ " } else { "" }, damage),
                NoticeTone::Combat,
            );
            if mob_health.hp == 0 {
                mob_health.alive = false;
                runtime.respawn_tick = tick + MOB_RESPAWN_SECS * hz;
                runtime.target = None;
                let xp = 25 * (100 + stats.xp_boost) / 100;
                let crystals = 1 + i64::from(roll(stats.extra_drop));
                let potions = i64::from(mob_info.kind == MobKind::Sombra && runtime.index % 2 == 1);
                commands.spawn((
                    Position::new(mob_position.x, mob_position.z),
                    LootInfo {
                        xp,
                        crystals,
                        potions,
                    },
                    Realm(session.realm.clone()),
                    LootRuntime {
                        owner: session.character_id.clone(),
                        expires_tick: tick + LOOT_EXPIRE_SECS * hz,
                    },
                    Replicate::to_clients(NetworkTarget::Single(session.peer_id)),
                ));
            }
        }
    }
}

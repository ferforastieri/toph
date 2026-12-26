use super::*;
use toph_game_data::skills::{Effect, Skill};
impl PlayerSession {
    pub(super) fn spend_skill(
        &mut self,
        tick: u64,
        vitals: &mut PlayerVitals,
        stats: &Stats,
    ) -> bool {
        if tick < self.next_skill || i64::from(vitals.mana) < stats.mana_cost {
            return false;
        }
        self.next_skill = tick + self.skill.cooldown * u64::from(TICK_HZ);
        vitals.mana -= stats.mana_cost as i32;
        true
    }
}

type SupportTarget = (
    Entity,
    &'static Position,
    &'static mut PlayerSession,
    &'static mut PlayerVitals,
    &'static mut PlayerAction,
    &'static ActionState<PlayerInput>,
);

pub(super) fn support(
    resources: Res<ServerResources>,
    timeline: Res<LocalTimeline>,
    parties: Res<social::Parties>,
    mut players: Query<SupportTarget>,
    mut senders: Query<&mut MessageSender<GameEvent>, With<ClientOf>>,
) {
    let tick = now_tick(&timeline);
    let mut casts = Vec::new();
    for (id, pos, mut session, mut hp, mut action, input) in &mut players {
        let skill = session.skill;
        if !hp.alive
            || !input.0.skill
            || input.0.pvp
            || tick < session.next_attack_tick
            || !is_support(skill)
        {
            continue;
        }
        let stats = session.combat_stats(hp.level, tick);
        if !session.spend_skill(tick, &mut hp, &stats) {
            notify(
                &mut senders,
                session.client,
                "Aguarde a recarga ou recupere mana",
                NoticeTone::Info,
            );
            continue;
        }
        session.next_attack_tick = tick + u64::from(TICK_HZ);
        set_action(&mut action, &mut session, ActionKind::Skill, tick);
        casts.push((id, *pos, skill, stats.magic_attack));
    }
    for (caster, origin, skill, power) in casts {
        for (id, pos, mut target, mut hp, ..) in &mut players {
            if !hp.alive
                || !parties.allies(caster, id)
                || origin.distance(*pos) > 12.
                || !resources.world.line_of_sight(origin, *pos)
            {
                continue;
            }
            let until = tick + 5 * u64::from(TICK_HZ);
            match skill.effect {
                Effect::Guard => target.guard_until = until,
                Effect::Inspire => target.inspired_until = until,
                Effect::Heal => hp.hp = (hp.hp + (power * skill.power / 100) as i32).min(hp.max_hp),
                _ => continue,
            }
            notify(&mut senders, target.client, skill.name, NoticeTone::Combat);
        }
    }
}

pub(super) fn is_support(skill: Skill) -> bool {
    matches!(skill.effect, Effect::Guard | Effect::Heal | Effect::Inspire)
}

pub(super) fn on_hit(
    skill: Skill,
    hp: &mut PlayerVitals,
    damage: i32,
    next_attack: &mut u64,
    tick: u64,
) {
    match skill.effect {
        Effect::Siphon => hp.hp = (hp.hp + damage / 4).min(hp.max_hp),
        Effect::Stagger => *next_attack = (*next_attack).max(tick + u64::from(TICK_HZ) * 2),
        _ => {}
    }
}

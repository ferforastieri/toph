use super::*;
use toph_game_data::skills::{Effect, Skill};
pub(super) fn describe(skill: Skill) -> String {
    let power = skill.power;
    match skill.effect {
        Effect::Guard => format!("Grupo · reduz dano em {power}% por 5 s"),
        Effect::Inspire => format!("Grupo · aumenta dano em {power}% por 5 s"),
        Effect::Heal => format!("Grupo · cura {power}% do ataque mágico"),
        effect => {
            let stat = if skill.physical { "físico" } else { "mágico" };
            let extra = match effect {
                Effect::Siphon => " · recupera 25% do dano",
                Effect::Stagger => " · atrasa ataque em 2 s",
                _ => "",
            };
            format!("{power}% do ataque {stat}{extra}")
        }
    }
}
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
        casts.push((id, *pos, skill, stats.magic_attack, session.realm.clone()));
    }
    for (caster, origin, skill, power, realm) in casts {
        for (id, pos, mut target, mut hp, ..) in &mut players {
            if !hp.alive
                || target.realm != realm
                || !parties.allies(caster, id)
                || origin.distance(*pos) > 12.
                || !resources.world.line_of_sight(origin, *pos)
            {
                continue;
            }
            let until = tick + 5 * u64::from(TICK_HZ);
            match skill.effect {
                Effect::Guard => target.guard = (until, skill.power),
                Effect::Inspire => target.inspired = (until, skill.power),
                Effect::Heal => {
                    hp.hp =
                        (hp.hp.saturating_add((power * skill.power / 100) as i32)).min(hp.max_hp)
                }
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
        Effect::Siphon => hp.hp = (hp.hp.saturating_add(damage / 4)).min(hp.max_hp),
        Effect::Stagger => *next_attack = (*next_attack).max(tick + u64::from(TICK_HZ) * 2),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use toph_game_data::skills::starter;
    #[test]
    fn starter_effects_and_descriptions_use_the_same_tuning() {
        for class in toph_game_data::CLASS_IDS {
            let skill = starter(class).unwrap();
            assert!(describe(skill).contains(&format!("{}%", skill.power)));
        }
        let mut hp = PlayerVitals {
            hp: 80,
            max_hp: 100,
            alive: true,
            level: 1,
            mana: 10,
            max_mana: 10,
        };
        let mut next = 0;
        on_hit(starter("thief").unwrap(), &mut hp, 40, &mut next, 1);
        assert_eq!(hp.hp, 90);
        on_hit(starter("wizard").unwrap(), &mut hp, 40, &mut next, 1);
        assert_eq!(next, 1 + 2 * u64::from(TICK_HZ));
        assert_eq!(hp.hp, 90);
    }
}

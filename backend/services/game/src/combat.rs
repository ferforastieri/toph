use std::collections::HashMap;
use toph_persistence::models::Progress;
use toph_protocol::{CombatView, DropView, MobView, balance::Stats};
use toph_simulation::{PlayerState, Simulation};
use uuid::Uuid;

pub enum Action {
    Attack(u32, bool),
    Collect(String),
    Drink,
}

fn roll(chance: i64) -> bool {
    (Uuid::new_v4().as_u128() % 100) < chance.clamp(0, 100) as u128
}

fn distance(p: &PlayerState, x: f32, y: f32) -> f32 {
    (p.x - x).hypot(p.y - y)
}

struct Mob {
    body: MobView,
    respawn: u64,
    next_hit: u64,
    target: String,
}

fn spawn_group() -> Vec<Mob> {
    [(0., -6.), (-4., -10.), (4., -12.), (0., 9.)]
        .into_iter()
        .enumerate()
        .map(|(i, (x, y))| {
            let casting = i % 2 != 0;
            let max_hp = if casting { 160 } else { 100 };
            Mob {
                body: MobView {
                    id: i as u32 + 1,
                    strike_tick: 0,
                    x,
                    y,
                    hp: max_hp,
                    max_hp,
                    casting,
                },
                respawn: 0,
                next_hit: 0,
                target: String::new(),
            }
        })
        .collect()
}

pub struct Fighter {
    pub id: String,
    class: String,
    pub stats: Stats,
    level: i64,
    hp: i64,
    mana: i64,
    xp: i64,
    crystals: i64,
    potions: i64,
    next_attack: u64,
    recover: u64,
    pub action_tick: u64,
    pub action: String,
    notice: (u64, String),
    loot: Vec<(u64, DropView)>,
}

impl Fighter {
    fn new(id: String, class: String, progress: Progress, base: Stats) -> Self {
        let stats = base.at_level(progress.level);
        Self {
            id,
            class,
            stats,
            level: progress.level,
            hp: (progress.hp_percent * stats.max_hp / 100)
                .clamp(i64::from(progress.hp_percent > 0), stats.max_hp),
            mana: (progress.mana_percent * stats.max_mana / 100).clamp(0, stats.max_mana),
            xp: progress.xp,
            crystals: progress.crystals,
            potions: progress.potions,
            next_attack: 0,
            recover: 0,
            action_tick: 0,
            action: String::new(),
            notice: (0, String::new()),
            loot: vec![],
        }
    }
    pub fn progress(&self) -> Progress {
        Progress {
            hp_percent: (self.hp * 100 + self.stats.max_hp - 1) / self.stats.max_hp,
            mana_percent: (self.mana * 100 + self.stats.max_mana - 1) / self.stats.max_mana,
            level: self.level,
            xp: self.xp,
            crystals: self.crystals,
            potions: self.potions,
        }
    }
    pub fn alive(&self) -> bool {
        self.hp > 0
    }
    fn adjust(&mut self, base: Stats) {
        let stats = base.at_level(self.level);
        if self.stats == stats {
            return;
        }
        self.hp = (self.hp * stats.max_hp / self.stats.max_hp).max(i64::from(self.hp > 0));
        self.mana = self.mana * stats.max_mana / self.stats.max_mana;
        self.stats = stats;
    }
    fn note(&mut self, tick: u64, text: impl Into<String>) {
        self.notice = (tick, text.into());
    }
    fn attack(&mut self, mob: &mut Mob, skill: bool, tick: u64, hz: u64) {
        let s = self.stats;
        if skill && self.mana < s.mana_cost {
            self.note(tick, "mana");
            return;
        }
        if skill {
            self.mana -= s.mana_cost;
        }
        self.action_tick = tick;
        self.action = if skill { "skill" } else { "attack" }.into();
        self.next_attack = tick + (s.interval_ms as u64 * hz).div_ceil(1000);
        if mob.target.is_empty() {
            mob.next_hit = tick + hz;
        }
        mob.target = self.id.clone();
        if !roll(s.accuracy - 5) {
            self.note(tick, "miss");
            return;
        }
        let critical = roll(s.crit);
        let power = if skill {
            s.magic_attack
        } else {
            s.physical_attack
        };
        let bonus = 100 + s.damage_boost + s.monster_boost + if skill { s.skill_boost } else { 0 };
        let damage =
            (power * bonus * (if critical { 100 + s.crit_damage } else { 100 }) / 10000).max(1);
        mob.body.hp = (mob.body.hp - damage).max(0);
        self.note(
            tick,
            format!("{}{}", if critical { "✦ " } else { "" }, damage),
        );
        if mob.body.hp == 0 {
            mob.target.clear();
            mob.respawn = tick + hz * 12;
            self.loot.push((
                tick + hz * 90,
                DropView {
                    id: Uuid::new_v4().to_string(),
                    x: mob.body.x,
                    y: mob.body.y,
                    xp: 25 * (100 + s.xp_boost) / 100,
                    crystals: 1 + i64::from(roll(s.extra_drop)),
                    potions: i64::from(mob.body.casting),
                },
            ));
        }
    }
    fn defend(&mut self, magic: bool, tick: u64, hz: u64) {
        let s = self.stats;
        if roll(s.evasion) {
            self.note(tick, "evade");
            return;
        }
        let defense = if magic {
            s.magic_defense
        } else {
            s.physical_defense
        };
        let mut damage = if magic { 42 } else { 30 };
        if roll(15 - s.crit_evasion) {
            damage = damage * (150 - s.crit_reduction).max(100) / 100;
        }
        damage = damage * 100 / (100 + defense);
        damage = damage * (100 - s.monster_reduction) * (100 - s.damage_reduction) / 10000;
        if magic {
            damage = damage * (100 - s.skill_reduction) / 100;
        }
        self.hp = (self.hp - damage.max(1)).max(0);
        self.recover = tick + hz * 5;
        self.note(
            tick,
            if self.hp == 0 {
                "down".into()
            } else {
                format!("−{}", damage.max(1))
            },
        );
    }
    fn collect(&mut self, p: &PlayerState, id: &str, tick: u64) {
        let Some(index) = self
            .loot
            .iter()
            .position(|(expires, d)| *expires > tick && d.id == id)
        else {
            return;
        };
        let drop = &self.loot[index].1;
        if distance(p, drop.x, drop.y) > 3.0 {
            self.note(tick, "far");
            return;
        }
        let (_, drop) = self.loot.swap_remove(index);
        self.crystals += drop.crystals;
        self.potions += drop.potions;
        self.xp += drop.xp;
        while self.level < 110 && self.xp >= self.level * 100 {
            self.xp -= self.level * 100;
            self.level += 1;
        }
        if self.level >= 110 {
            self.xp = 0;
        }
        self.note(tick, format!("+{} XP", drop.xp));
    }
}

pub struct Combat {
    hz: u64,
    pub fighters: HashMap<String, Fighter>,
    enemies: HashMap<String, Vec<Mob>>,
    pub profiles: HashMap<String, Stats>,
    pending: HashMap<String, Action>,
}
impl Combat {
    pub fn new(hz: u32) -> Self {
        Self {
            hz: u64::from(hz.max(1)),
            fighters: HashMap::new(),
            enemies: HashMap::new(),
            profiles: HashMap::new(),
            pending: HashMap::new(),
        }
    }
    pub fn join(
        &mut self,
        session: &str,
        id: &str,
        class: &str,
        progress: Progress,
        tick: u64,
    ) -> bool {
        if self.fighters.values().any(|f| f.id == id) {
            return false;
        }
        let base = self
            .profiles
            .get(class)
            .copied()
            .unwrap_or_else(|| Stats::initial(class));
        let mut fighter = Fighter::new(id.into(), class.into(), progress, base);
        if !fighter.alive() {
            fighter.recover = tick + 5 * self.hz;
            fighter.note(tick, "down");
        }
        self.fighters.insert(session.to_owned(), fighter);
        true
    }
    pub fn leave(&mut self, session: &str) {
        if let Some(f) = self.fighters.remove(session) {
            self.release_target(&f.id);
        }
        self.pending.remove(session);
    }
    fn release_target(&mut self, id: &str) {
        for mob in self.enemies.values_mut().flatten() {
            if mob.target == id {
                mob.target.clear();
            }
        }
    }
    pub fn act(&mut self, session: String, action: Action) {
        self.pending.insert(session, action);
    }
    pub fn tick(&mut self, sim: &mut Simulation) {
        let tick = sim.tick_count();
        let players = sim.players();
        for p in &players {
            let mobs = self
                .enemies
                .entry(p.realm.clone())
                .or_insert_with(spawn_group);
            let f = self.fighters.get_mut(&p.session_id).unwrap();
            let base = self
                .profiles
                .get(&f.class)
                .copied()
                .unwrap_or_else(|| Stats::initial(&f.class));
            f.adjust(base);
            f.loot.retain(|(expires, _)| *expires > tick);
            if f.hp == 0 {
                if tick < f.recover {
                    continue;
                }
                f.hp = f.stats.max_hp;
                f.mana = f.stats.max_mana;
                f.note(tick, "ready");
            }
            if tick.is_multiple_of(self.hz) {
                f.mana = (f.mana + f.stats.mana_regen).min(f.stats.max_mana);
                if tick >= f.recover {
                    f.hp = (f.hp + f.stats.hp_regen).min(f.stats.max_hp);
                }
            }
            match self.pending.remove(&p.session_id) {
                Some(Action::Attack(target, skill)) if tick >= f.next_attack => {
                    if let Some(mob) = mobs
                        .iter_mut()
                        .find(|m| m.body.id == target && m.body.hp > 0)
                    {
                        if distance(p, mob.body.x, mob.body.y) <= f.stats.range as f32
                            && sim.clear_path((p.x, p.y), (mob.body.x, mob.body.y))
                        {
                            f.attack(mob, skill, tick, self.hz);
                        } else {
                            f.note(tick, "far");
                        }
                    }
                }
                Some(Action::Collect(id)) => {
                    f.collect(p, &id, tick);
                    f.adjust(base);
                }
                Some(Action::Drink) if f.potions > 0 && f.hp < f.stats.max_hp => {
                    f.potions -= 1;
                    f.hp = (f.hp + (f.stats.max_hp / 3).max(1)).min(f.stats.max_hp);
                    f.note(tick, "heal");
                }
                _ => {}
            }
            for mob in mobs {
                if mob.body.hp == 0 && tick >= mob.respawn {
                    mob.body.hp = mob.body.max_hp;
                }
                if mob.target != f.id || tick < mob.next_hit {
                    continue;
                }
                if f.hp == 0
                    || distance(p, mob.body.x, mob.body.y) > 40.
                    || !sim.clear_path((p.x, p.y), (mob.body.x, mob.body.y))
                {
                    mob.target.clear();
                    continue;
                }
                mob.body.strike_tick = tick;
                f.defend(mob.body.casting, tick, self.hz);
                mob.next_hit = tick + 2 * self.hz;
                if f.hp == 0 {
                    sim.queue_move(&p.session_id, 0., 0.);
                    self.release_target(&p.character_id);
                    break;
                }
            }
        }
        self.pending.clear();
    }
    pub fn view(&self, p: &PlayerState) -> CombatView {
        let f = &self.fighters[&p.session_id];
        CombatView {
            hp: f.hp,
            mana: f.mana,
            stats: f.stats,
            xp: f.xp,
            level: f.level,
            next_xp: if f.level == 110 { 0 } else { 100 * f.level },
            crystals: f.crystals,
            potions: f.potions,
            feedback_tick: f.notice.0,
            feedback: f.notice.1.clone(),
            drops: f.loot.iter().map(|(_, d)| d.clone()).collect(),
            mobs: self.enemies[&p.realm]
                .iter()
                .filter(|m| m.body.hp > 0 && distance(p, m.body.x, m.body.y) < 60.)
                .map(|m| m.body.clone())
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use toph_simulation::{Position, WorldBounds};

    fn fixture(stats: Stats) -> (Simulation, Combat) {
        let mut sim = Simulation::new(
            "solmar",
            WorldBounds {
                half_width: 100.,
                half_height: 100.,
            },
            10,
        );
        let mut combat = Combat::new(10);
        combat.profiles.insert("soldier".into(), stats);
        for (id, realm) in [("one", "A"), ("two", "B"), ("three", "A")] {
            let progress = Progress {
                hp_percent: 100,
                mana_percent: 100,
                level: 1,
                xp: 0,
                crystals: 0,
                potions: 0,
            };
            assert!(combat.join(id, id, "soldier", progress.clone(), 0));
            assert!(!combat.join("duplicate", id, "soldier", progress, 0));
            sim.spawn_player(
                realm.into(),
                id.into(),
                1,
                id.into(),
                id.into(),
                "soldier".into(),
                1,
                Position::default(),
            );
        }
        (sim, combat)
    }
    fn advance(sim: &mut Simulation, combat: &mut Combat, ticks: usize) {
        for _ in 0..ticks {
            sim.tick();
            combat.tick(sim);
        }
    }
    #[test]
    fn loot_is_private_requires_proximity_and_is_consumed_once() {
        let stats = Stats {
            physical_attack: 100,
            crit: 0,
            extra_drop: 100,
            xp_boost: 400,
            ..Stats::initial("soldier")
        };
        let (mut sim, mut combat) = fixture(stats);
        combat.act("one".into(), Action::Attack(1, false));
        advance(&mut sim, &mut combat, 1);
        assert_eq!(combat.enemies["A"][0].body.hp, 0);
        assert_eq!(combat.enemies["B"][0].body.hp, 100);
        let id = combat.fighters["one"].loot[0].1.id.clone();
        combat.act("one".into(), Action::Collect(id.clone()));
        advance(&mut sim, &mut combat, 1);
        assert_eq!(combat.fighters["one"].notice.1, "far");
        for who in ["one", "three"] {
            sim.queue_move(who, 0., -1.);
        }
        advance(&mut sim, &mut combat, 8);
        for who in ["one", "three"] {
            sim.queue_move(who, 0., 0.);
            combat.act(who.into(), Action::Collect(id.clone()));
        }
        advance(&mut sim, &mut combat, 1);
        combat.act("one".into(), Action::Collect(id));
        advance(&mut sim, &mut combat, 1);
        let f = &combat.fighters["one"];
        assert_eq!((f.xp, f.level, f.crystals), (25, 2, 2));
        assert_eq!(f.stats, stats.at_level(2));
        assert_eq!(combat.fighters["three"].crystals, 0);
        advance(&mut sim, &mut combat, 110);
        assert_eq!(combat.enemies["A"][0].body.hp, 100);
    }

    #[test]
    fn skill_checks_range_cooldown_and_mana_after_profile_change() {
        let stats = Stats {
            max_mana: 14,
            mana_regen: 0,
            range: 3,
            crit: 0,
            ..Stats::initial("soldier")
        };
        let (mut sim, mut combat) = fixture(stats);
        combat.act("one".into(), Action::Attack(1, true));
        advance(&mut sim, &mut combat, 1);
        assert_eq!(combat.fighters["one"].mana, 14);
        combat.profiles.get_mut("soldier").unwrap().range = 10;
        combat.act("one".into(), Action::Attack(1, true));
        advance(&mut sim, &mut combat, 1);
        assert_eq!(combat.fighters["one"].mana, 0);
        combat.act("one".into(), Action::Attack(1, false));
        advance(&mut sim, &mut combat, 9);
        assert_eq!(combat.enemies["A"][0].body.hp, 60);
        combat.act("one".into(), Action::Attack(1, true));
        advance(&mut sim, &mut combat, 1);
        assert_eq!(combat.fighters["one"].action_tick, 2);
        assert_eq!(combat.fighters["one"].mana, 0);
    }

    #[test]
    fn lethal_retaliation_stops_motion_and_actions_until_recovery() {
        let stats = Stats {
            max_hp: 1,
            evasion: 0,
            crit: 0,
            ..Stats::initial("soldier")
        };
        let (mut sim, mut combat) = fixture(stats);
        combat.act("one".into(), Action::Attack(1, false));
        sim.queue_move("one", 0., -1.);
        advance(&mut sim, &mut combat, 11);
        assert!(!combat.fighters["one"].alive());
        let pos = sim.position_for_character("one");
        combat.act("one".into(), Action::Attack(1, false));
        advance(&mut sim, &mut combat, 49);
        assert_eq!(sim.position_for_character("one"), pos);
        assert_eq!(combat.fighters["one"].action_tick, 1);
        assert!(!combat.fighters["one"].alive());
        advance(&mut sim, &mut combat, 1);
        assert!(combat.fighters["one"].alive());
    }
}

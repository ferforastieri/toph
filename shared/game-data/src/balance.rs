use serde::{Deserialize, Serialize};

// Single source of bounds, wire names and initial values for the server and editor.
macro_rules! attributes {
    ($($key:ident: $default:literal, $min:literal, $max:literal;)*) => {
        #[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
        #[serde(deny_unknown_fields, rename_all="camelCase")]
        pub struct Stats { $(pub $key: i64,)* }
        impl Stats {
            pub const MIN: Self = Self { $($key: $min,)* };
            pub const MAX: Self = Self { $($key: $max,)* };
            pub fn valid(&self) -> bool {
                self.mana_cost <= self.max_mana && $(($min..=$max).contains(&self.$key) &&)* true
            }
        }
        impl Default for Stats {
            fn default() -> Self { Self { $($key: $default,)* } }
        }
    }
}

attributes! {
    max_hp: 240, 1, 100000;
    max_mana: 100, 1, 100000;
    hp_regen: 6, 0, 10000;
    mana_regen: 5, 0, 10000;
    physical_attack: 32, 1, 10000;
    magic_attack: 24, 1, 10000;
    physical_defense: 10, 0, 10000;
    magic_defense: 8, 0, 10000;
    accuracy: 100, 1, 300;
    evasion: 10, 0, 95;
    crit: 15, 0, 100;
    crit_evasion: 3, 0, 100;
    crit_damage: 60, 0, 500;
    crit_reduction: 0, 0, 100;
    damage_boost: 0, 0, 500;
    damage_reduction: 0, 0, 95;
    skill_boost: 70, 0, 500;
    skill_reduction: 0, 0, 95;
    monster_boost: 0, 0, 500;
    monster_reduction: 0, 0, 95;
    mana_cost: 14, 0, 10000;
    interval_ms: 650, 200, 5000;
    range: 4, 2, 40;
    growth: 2, 0, 20;
    xp_boost: 0, 0, 500;
    extra_drop: 5, 0, 100;
}

impl Stats {
    pub fn initial(class: &str) -> Self {
        let mut s = Self::default();
        match class {
            "warrior" => {
                s.physical_attack = 42;
                s.max_hp = 300;
            }
            "guardian" => {
                s.max_hp = 360;
                s.physical_defense = 24;
                s.magic_defense = 20;
            }
            "thief" => {
                s.crit = 32;
                s.evasion = 25;
                s.interval_ms = 450;
            }
            "archer" => {
                s.range = 22;
                s.accuracy = 115;
                s.crit = 22;
            }
            "priest" => {
                s.range = 14;
                s.magic_attack = 36;
                s.hp_regen = 12;
            }
            "wizard" => {
                s.range = 20;
                s.magic_attack = 52;
                s.max_mana = 160;
            }
            "idoll" => {
                s.range = 12;
                s.magic_attack = 37;
                s.mana_regen = 10;
            }
            "magician" => {
                s.range = 15;
                s.magic_attack = 41;
                s.skill_boost = 100;
            }
            "soldier" => {
                s.range = 30;
                s.physical_attack = 48;
                s.interval_ms = 900;
                s.accuracy = 110;
            }
            _ => {}
        }
        s
    }

    pub fn at_level(mut self, level: i64) -> Self {
        let factor = 100 + (level.clamp(1, 110) - 1) * self.growth;
        for value in [
            &mut self.max_hp,
            &mut self.max_mana,
            &mut self.physical_attack,
            &mut self.magic_attack,
            &mut self.physical_defense,
            &mut self.magic_defense,
        ] {
            *value = *value * factor / 100;
        }
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BalanceChange {
    pub revision: i64,
    pub stats: Stats,
    pub reason: String,
}

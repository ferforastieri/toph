use super::*;

#[derive(Clone, Copy, Debug)]
pub struct PrestigeTier {
    pub id: &'static str,
    pub level: i64,
    pub color: &'static str,
}

pub const PRESTIGE_TIERS: [PrestigeTier; 11] = [
    PrestigeTier {
        id: "bronze",
        level: 10,
        color: "#a96743",
    },
    PrestigeTier {
        id: "silver",
        level: 20,
        color: "#b9c8cb",
    },
    PrestigeTier {
        id: "gold",
        level: 30,
        color: "#d2a53f",
    },
    PrestigeTier {
        id: "platinum",
        level: 40,
        color: "#d6e2e4",
    },
    PrestigeTier {
        id: "topaz",
        level: 50,
        color: "#d8842e",
    },
    PrestigeTier {
        id: "amethyst",
        level: 60,
        color: "#955dcc",
    },
    PrestigeTier {
        id: "obsidian",
        level: 70,
        color: "#536172",
    },
    PrestigeTier {
        id: "jade",
        level: 80,
        color: "#679a84",
    },
    PrestigeTier {
        id: "ruby",
        level: 90,
        color: "#bd334c",
    },
    PrestigeTier {
        id: "fernandium",
        level: 100,
        color: "#5f88a6",
    },
    PrestigeTier {
        id: "miriamite",
        level: 110,
        color: "#eadfd3",
    },
];

pub const MAX_LEVEL: i64 = 110;

pub fn clamp_level(level: i64) -> i64 {
    level.clamp(0, MAX_LEVEL)
}

pub fn prestige_tier_for_level(level: i64) -> PrestigeTier {
    let level = clamp_level(level);
    PRESTIGE_TIERS
        .iter()
        .rev()
        .copied()
        .find(|tier| level >= tier.level)
        .unwrap_or(PRESTIGE_TIERS[0])
}

pub fn next_prestige_tier(level: i64) -> Option<PrestigeTier> {
    let level = clamp_level(level);
    PRESTIGE_TIERS
        .iter()
        .copied()
        .find(|tier| tier.level > level)
}

pub fn class_id_or_warrior(id: &str) -> &'static str {
    crate::i18n::class_id_or_warrior(id)
}

struct Digit {
    width: i64,
    outline: &'static str,
    facet: &'static str,
}

const DIGITS: [Digit; 10] = [
    Digit {
        width: 72,
        outline: "M36 0C43 9 72 9 72 50S43 91 36 100C29 91 0 91 0 50S29 9 36 0ZM36 11C13 23 13 77 36 89C59 77 59 23 36 11Z",
        facet: "M35 5C8 15 4 38 6 57Q8 24 35 5M37 95Q66 83 66 48Q62 78 37 95",
    },
    Digit {
        width: 50,
        outline: "M0 25Q22 13 34 0L33 22V76Q33 90 50 92L50 99Q25 94 0 99V92Q15 90 15 76V29L1 35Z",
        facet: "M5 26L30 9L19 24V75L17 85Q23 81 23 68V20ZM24 89L41 95L18 92Z",
    },
    Digit {
        width: 68,
        outline: "M1 34C4 11 20 3 36 0C50 4 65 10 65 29C65 49 40 58 16 82Q28 77 42 81Q57 85 68 68L62 99C41 91 20 101 0 99V90C10 68 46 48 46 27C46 9 20 3 12 28L21 29L10 43Z",
        facet: "M34 5Q57 12 54 33Q64 13 34 5M5 89Q18 80 39 85L55 84Q41 94 22 88Z",
    },
    Digit {
        width: 67,
        outline: "M1 29Q9 6 35 0C65 5 76 29 46 46C80 55 72 93 33 100Q10 96 0 77L11 65Q17 85 33 90C55 85 53 55 31 54L16 56L22 44C54 38 51 10 33 10Q18 13 11 35Z",
        facet: "M34 5Q65 15 50 34Q56 14 34 5M32 49C62 49 73 77 43 92Q73 65 32 49",
    },
    Digit {
        width: 74,
        outline: "M0 62L45 5L61 0Q56 12 56 23V58Q67 58 74 51L70 70H56V80Q56 91 66 94V100Q47 96 29 100V94Q39 91 39 80V70H17L0 74ZM15 58H39V26Z",
        facet: "M43 17L52 8L43 58ZM6 65L16 61H65L48 65Z",
    },
    Digit {
        width: 65,
        outline: "M10 3Q43 10 65 0L59 24Q42 18 19 20L15 40C45 31 65 45 65 67Q65 91 31 100Q9 95 0 78L12 66Q16 84 32 90C58 82 50 41 4 53Z",
        facet: "M13 8Q41 14 59 6L46 13L17 15ZM20 44Q58 41 58 70Q54 47 20 44",
    },
    Digit {
        width: 70,
        outline: "M62 0L58 12C37 15 22 31 19 48Q28 40 42 37C81 39 79 89 36 100Q0 91 0 57Q0 10 62 0ZM19 59Q17 80 36 90Q54 81 50 61Q45 38 19 59Z",
        facet: "M45 8Q8 24 6 62Q3 23 45 8M36 43Q63 42 64 69Q57 47 36 43",
    },
    Digit {
        width: 69,
        outline: "M4 0Q32 7 69 2V12Q58 28 52 39L61 36L56 48L47 51Q38 76 40 95L18 100Q20 77 30 56L18 61L23 49L36 45Q43 31 53 19H25Q9 19 0 36Z",
        facet: "M8 6Q32 11 60 6L49 12H12ZM25 92Q27 66 49 36Q33 62 25 92",
    },
    Digit {
        width: 70,
        outline: "M35 0C70 8 77 30 51 47C83 65 71 91 35 100C0 91 -13 66 19 49C-7 32 0 8 35 0ZM35 10Q4 24 42 42Q60 21 35 10ZM27 54Q4 76 35 90Q70 75 27 54Z",
        facet: "M12 16Q0 37 35 50Q82 71 48 89Q73 70 29 52Q-4 35 12 16M35 5Q62 13 58 30Q56 15 35 5",
    },
    Digit {
        width: 70,
        outline: "M8 100L12 88C33 85 48 69 51 52Q42 60 28 63C-11 61 -9 11 34 0Q70 9 70 43Q70 90 8 100ZM51 41Q53 20 34 10Q16 19 20 39Q25 62 51 41Z",
        facet: "M34 5Q4 17 7 41Q8 23 34 5M64 34Q67 77 19 92Q62 75 64 34",
    },
];

pub fn level_number(value: i64, class: &str) -> AnyView {
    let text = value.to_string();
    let mut x = 0i64;
    let mut items: Vec<AnyView> = Vec::new();
    for ch in text.chars() {
        let Some(digit) = ch.to_digit(10).map(|d| &DIGITS[d as usize]) else {
            continue;
        };
        if x > 0 {
            x += 8;
        }
        let transform = format!("translate({x} 0)");
        let outline = digit.outline;
        let facet = digit.facet;
        items.push(
            view! {
                <g transform=transform>
                    <path d=outline fill="url(#toph-level-gradient)" fill-rule="evenodd" stroke="#fff0ba" stroke-width="1.8" stroke-linejoin="round" />
                    <path d=facet fill="#fffde1" />
                </g>
            }
            .into_any(),
        );
        x += digit.width;
    }
    let view_box = format!("-4 -4 {} 108", x + 8);
    let container_class = class.to_string();
    view! {
        <span class=container_class>
            <span class="sr-only">{value}</span>
            <svg aria-hidden="true" viewBox=view_box class="level-number" shape-rendering="geometricPrecision">
                <defs>
                    <linearGradient id="toph-level-gradient" x2=".15" y2="1">
                        <stop stop-color="#fffde2" />
                        <stop offset=".2" stop-color="#ffdc89" />
                        <stop offset=".43" stop-color="#df9844" />
                        <stop offset=".5" stop-color="#ffe8a1" />
                        <stop offset=".56" stop-color="#fffad7" />
                        <stop offset=".85" stop-color="#d28e40" />
                        <stop offset="1" stop-color="#fff1b1" />
                    </linearGradient>
                </defs>
                {items.into_iter().collect_view()}
            </svg>
        </span>
    }
    .into_any()
}

pub fn class_crest(
    class_id: &str,
    tier: &str,
    selected: bool,
    extra: &str,
    opacity: Option<f32>,
) -> AnyView {
    let material = PRESTIGE_TIERS
        .iter()
        .find(|item| item.id == tier)
        .copied()
        .unwrap_or(PRESTIGE_TIERS[0]);
    let class_id = class_id_or_warrior(class_id);
    let tier = material.id;
    let mut style = format!("--metal: {}", material.color);
    if let Some(opacity) = opacity {
        style.push_str(&format!("; opacity: {opacity}"));
    }
    let crest_path = format!("/media/classes/{class_id}.svg");
    let tier_path = format!("/media/prestige/{tier}.svg");
    view! {
        <span aria-hidden="true" data-crest=class_id data-order=tier
            class=format!("isolate grid aspect-square shrink-0 transition-opacity duration-300 {extra}") style=style>
            <img class="col-start-1 row-start-1 size-full object-contain" src=tier_path alt="" width="400" height="400" />
            <span class="crest-core relative col-start-1 row-start-1">
                <img class="relative size-full object-contain" src=crest_path alt="" width="400" height="400" />
            </span>
            {selected.then(|| view! {
                <img class="col-start-1 row-start-1 size-full object-contain" src="/media/prestige/selected.svg" alt="" width="400" height="400" />
            })}
        </span>
    }
    .into_any()
}

pub fn prestige_badge(
    locale: Locale,
    class_id: &str,
    level: i64,
    selected: bool,
    extra: &str,
) -> AnyView {
    let normalized = clamp_level(level);
    let tier = prestige_tier_for_level(normalized);
    let class_id = class_id_or_warrior(class_id);
    let tier_name = crate::MESSAGES.t(locale, &format!("Prestige.tiers.{}.name", tier.id));
    let level_label = crate::MESSAGES.tf(
        locale,
        "Classes.level",
        &[("level", &normalized.to_string())],
    );
    let aria = format!("{tier_name}, {level_label}");
    let brightness = if normalized < 10 {
        format!("{:.2}", 0.85 + (normalized as f32 / 10.0) * 0.15)
    } else {
        "1".into()
    };
    view! {
        <div class=format!("prestige-badge relative aspect-square shrink-0 {extra}") data-level=normalized.to_string()
            data-tier=tier.id style=format!("--crest-light: {brightness}") aria-label=aria>
            <div class="absolute inset-0 size-full">
                {class_crest(class_id, tier.id, selected, "absolute inset-0 size-full", None)}
            </div>
            <span class="prestige-badge__plate absolute inset-0" aria-hidden="true"></span>
            {level_number(normalized, "prestige-badge__level")}
        </div>
    }
    .into_any()
}

#[derive(Clone, Debug)]
pub struct HudCharacter {
    pub name: String,
    pub archetype: String,
    pub level: i64,
    pub hp_percent: i64,
    pub mana_percent: i64,
}

impl From<&crate::api::Character> for HudCharacter {
    fn from(value: &crate::api::Character) -> Self {
        Self {
            name: value.name.clone(),
            archetype: value.archetype.clone(),
            level: value.level,
            hp_percent: value.hp_percent,
            mana_percent: value.mana_percent,
        }
    }
}

pub fn character_hud(locale: Locale, hero: &HudCharacter) -> AnyView {
    let class_name = crate::MESSAGES.t(
        locale,
        &format!(
            "Classes.items.{}.name",
            class_id_or_warrior(&hero.archetype)
        ),
    );
    let hp_label = crate::MESSAGES.t(locale, "Play.health");
    let mana_label = crate::MESSAGES.t(locale, "Play.mana");
    let mana_label_attr = mana_label.clone();
    let hp = hero.hp_percent.clamp(0, 100);
    let mana = hero.mana_percent.clamp(0, 100);
    view! {
        <div class="character-hud">
            {prestige_badge(locale, &hero.archetype, hero.level, false, "hud-crest")}
            <div class="grid min-w-0 gap-1">
                <div class="flex min-w-0 items-baseline justify-between gap-1 leading-none">
                    <h3 class="truncate font-semibold text-[#ffedbf]" title=hero.name.clone()>{hero.name.clone()}</h3>
                    <span class="text-xs text-[#b7e9cc]">{class_name}</span>
                </div>
                <div class="hud-meter hud-hp" role="meter" aria-label=hp_label aria-valuemin="0" aria-valuemax="100" aria-valuenow=hp.to_string()>
                    <span class="hud-fill" style=format!("clip-path: inset(0 {}% 0 0)", 100 - hp)></span>
                    <span class="relative">"HP"</span>
                    <span class="relative">{format!("{hp}%")}</span>
                </div>
                <div class="hud-meter hud-mana" role="meter" aria-label=mana_label_attr aria-valuemin="0" aria-valuemax="100" aria-valuenow=mana.to_string()>
                    <span class="hud-fill" style=format!("clip-path: inset(0 {}% 0 0)", 100 - mana)></span>
                    <span class="relative">{mana_label}</span>
                    <span class="relative">{format!("{mana}%")}</span>
                </div>
            </div>
        </div>
    }
    .into_any()
}

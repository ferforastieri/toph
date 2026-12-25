pub mod account;
pub mod admin;
pub mod auth;
pub mod home;
pub mod pages;
pub mod play;

use std::collections::HashMap;

use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{Html, IntoResponse, Response};
use chrono::{Datelike, Utc};
use leptos::prelude::*;

use crate::api::Account;
use crate::i18n::{Locale, Page, localized_path, switch_locale_path};
use crate::state::AppState;

pub const CLASS_CHOOSER: &str = "grid grid-cols-9 gap-2 max-[1050px]:grid-cols-3 max-[520px]:gap-1";
pub const NAV_ITEM: &str = "toph-nav-item z-10 grid min-h-12 w-[clamp(114px,10.8vw,166px)] shrink-0 place-items-center px-3";
pub const NAV_MENU_LINK: &str = "toph-nav-item grid min-h-11 w-[210px] place-items-center px-6";

pub fn button_class(variant: &str, large: bool) -> String {
    let mut class = String::from(
        "toph-button inline-flex min-h-16 min-w-[min(250px,100%)] items-center justify-center gap-3 px-[clamp(2rem,12%,3rem)] py-4 font-display text-[.8rem] enabled:active:translate-y-px disabled:cursor-not-allowed",
    );
    if large {
        class.push_str(" min-h-[70px] min-w-[min(300px,100%)] text-[clamp(.78rem,1vw,.94rem)]");
    }
    class.push_str(" toph-button--");
    class.push_str(variant);
    class
}

pub fn alert_class(kind: &str) -> String {
    let base = "px-5 py-3 text-sm [clip-path:polygon(8px_0,100%_0,100%_calc(100%-8px),calc(100%-8px)_100%,0_100%,0_8px)]";
    if kind == "success" {
        format!("{base} bg-jade/10 text-[#d7f8e4] shadow-[inset_0_0_0_1px_#28b96f]")
    } else {
        format!("{base} bg-danger/15 text-[#ffd5da] shadow-[inset_0_0_0_1px_#a85c65]")
    }
}

#[derive(Clone, Debug)]
pub struct Seo {
    pub title: String,
    pub description: String,
    pub canonical: String,
    pub index: bool,
}

#[derive(Clone)]
pub struct ViewCtx {
    pub locale: Locale,
    pub page: Page,
    pub account: Option<Account>,
    pub path: String,
}

impl ViewCtx {
    pub fn t(&self, key: &str) -> String {
        crate::MESSAGES.t(self.locale, key)
    }

    pub fn tf(&self, key: &str, vars: &[(&str, &str)]) -> String {
        crate::MESSAGES.tf(self.locale, key, vars)
    }

    pub fn tp(&self, key: &str, count_var: &str, count: i64, extra: &[(&str, &str)]) -> String {
        crate::MESSAGES.t_plural(self.locale, key, count_var, count, extra)
    }

    pub fn path(&self, page: &Page) -> String {
        localized_path(self.locale, page)
    }

    pub fn switch_path(&self, to: Locale) -> String {
        switch_locale_path(&self.page, self.locale, to)
    }
}

pub fn public_seo(
    state: &AppState,
    ctx: &ViewCtx,
    title: &str,
    description: &str,
    index: bool,
) -> Seo {
    let canonical = format!(
        "{}{}",
        state.site_url,
        localized_path(ctx.locale, &ctx.page)
    );
    let full_title = if matches!(ctx.page, Page::Home) {
        title.to_string()
    } else {
        format!("{title} | Toph")
    };
    Seo {
        title: full_title,
        description: description.to_string(),
        canonical,
        index,
    }
}

// ---------------------------------------------------------------------------
// Prestige tiers, crests and level numbers
// ---------------------------------------------------------------------------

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

// ---------------------------------------------------------------------------
// Layout: header, footer, locale switcher, mobile navigation
// ---------------------------------------------------------------------------

pub fn pennant(locale: Locale) -> AnyView {
    let fill = match locale {
        Locale::Pt => "#078451",
        Locale::En => "#fff9de",
        Locale::Es => "#bd2334",
    };
    let inner = match locale {
        Locale::Pt => view! {
            <g>
                <path d="M4 14L18 5L32 14L18 24Z" fill="#ffdf46" />
                <circle cx="18" cy="14" r="5.5" fill="#153178" />
                <path d="M13 13Q18 12 23 16" fill="none" stroke="white" stroke-width="1.4" />
            </g>
        }.into_any(),
        Locale::En => view! {
            <g>
                <path d="M3 5H33M3 10H33M3 15H33M4 20H32M10 25H26" stroke="#b82842" stroke-width="2.6" />
                <path d="M3 3H18V16H3Z" fill="#1f3971" />
                <path d="M10 4L11 8L16 9L11 10L10 15L9 10L4 9L9 8Z" fill="#fff9db" />
            </g>
        }.into_any(),
        Locale::Es => view! {
            <g>
                <path d="M3 8H33V17L31 20H5L3 17Z" fill="#ffc13d" />
                <path d="M10 11H17V16L14 18L10 16Z" fill="#9e2839" stroke="#ffefd4" />
            </g>
        }.into_any(),
    };
    view! {
        <svg aria-hidden="true" viewBox="0 0 36 32" class="h-5 w-6 shrink-0 drop-shadow-sm">
            <path d="M2 2H34V17Q33 24 18 30Q3 24 2 17Z" stroke="#ffde94" stroke-width="2" fill=fill />
            {inner}
        </svg>
    }
    .into_any()
}

pub fn locale_switcher(ctx: &ViewCtx, mobile: bool) -> AnyView {
    let t = |key: &str| ctx.t(key);
    if mobile {
        let links = Locale::ALL
            .iter()
            .map(|item| {
                let href = ctx.switch_path(*item);
                let active = *item == ctx.locale;
                let code = item.country_code();
                let title = t(&format!("LocaleSwitcher.{}", item.code()));
                let title_attr = title.clone();
                let current = if active { "page" } else { "false" };
                view! {
                    <a class="toph-nav-item grid min-h-12 place-items-center px-2" aria-current=current href=href title=title_attr>
                        <span class="flex items-center justify-center gap-2" aria-hidden="true">
                            {pennant(*item)}
                            <span>{code}</span>
                        </span>
                        <span class="sr-only">{title}</span>
                    </a>
                }
            })
            .collect_view();
        view! {
            <div class="grid w-full grid-cols-3 gap-1" role="group" aria-label=t("LocaleSwitcher.label")>
                {links}
            </div>
        }
        .into_any()
    } else {
        let items = Locale::ALL
            .iter()
            .map(|item| {
                let href = ctx.switch_path(*item);
                let active = *item == ctx.locale;
                let current = if active { "page" } else { "false" };
                let label = t(&format!("LocaleSwitcher.{}", item.code()));
                let title = t(&format!("LocaleSwitcher.{}", item.code()));
                view! {
                    <a class="flex min-h-11 items-center gap-3 rounded px-3 text-sm text-moonsteel hover:bg-emerald-deep aria-[current=page]:text-jade-light"
                        href=href aria-current=current title=title>
                        {pennant(*item)}
                        <span class="truncate">{label}</span>
                    </a>
                }
            })
            .collect_view();
        let aria = format!(
            "{}: {}",
            t("LocaleSwitcher.label"),
            t(&format!("LocaleSwitcher.{}", ctx.locale.code()))
        );
        view! {
            <details class="relative">
                <summary class="flex min-h-11 cursor-pointer list-none items-center justify-center gap-1.5 [&::-webkit-details-marker]:hidden" aria-label=aria>
                    {pennant(ctx.locale)}
                    <span>{ctx.locale.country_code()}</span>
                    <span class="h-3 w-4 bg-[url('/media/controls/chevron.svg')] bg-contain bg-center bg-no-repeat" aria-hidden="true"></span>
                </summary>
                <div class="absolute bottom-full left-0 z-40 w-52 rounded-lg border border-ancient-gold/75 bg-abyss p-1 shadow-xl">
                    {items}
                </div>
            </details>
        }
        .into_any()
    }
}

pub fn session_links(ctx: &ViewCtx, close: bool) -> AnyView {
    let base = if close {
        "toph-button toph-mobile-sheet__account"
    } else {
        ""
    };
    let primary = if close {
        "toph-button toph-mobile-sheet__account toph-mobile-sheet__account--primary"
    } else {
        ""
    };
    let (login_href, register_href, client_href, shop_href) = (
        ctx.path(&Page::Login),
        ctx.path(&Page::Register),
        ctx.path(&Page::Account),
        ctx.path(&Page::Shop),
    );
    view! {
        {match &ctx.account {
            Some(_) => view! {
                <a class=base href=client_href.clone()>{ctx.t("Metadata.clientTitle")}</a>
                <a class=primary href=shop_href>{ctx.t("Navigation.shop")}</a>
            }.into_any(),
            None => view! {
                <a class=base href=login_href>{ctx.t("Navigation.login")}</a>
                <a class=primary href=register_href>{ctx.t("Navigation.register")}</a>
            }.into_any(),
        }}
    }
    .into_any()
}

pub fn account_links(ctx: &ViewCtx) -> AnyView {
    view! {
        <div class="toph-account-links">
            {locale_switcher(ctx, false)}
            {session_links(ctx, false)}
        </div>
    }
    .into_any()
}

pub fn account_action_button(ctx: &ViewCtx, class: String, label: String) -> AnyView {
    let href = if ctx.account.is_some() {
        ctx.path(&Page::Account)
    } else {
        ctx.path(&Page::Register)
    };
    let label = if ctx.account.is_some() {
        ctx.t("Metadata.clientTitle")
    } else {
        label
    };
    view! { <a class=class href=href>{label}</a> }.into_any()
}

fn nav_dropdown(ctx: &ViewCtx, label: String, items: Vec<(&'static str, String)>) -> AnyView {
    let links = items
        .into_iter()
        .map(|(key, href)| {
            let text = ctx.t(key);
            view! {
                <a class=NAV_MENU_LINK href=href role="menuitem">{text}</a>
            }
        })
        .collect_view();
    view! {
        <div class="toph-nav-dropdown relative shrink-0">
            <button class=NAV_ITEM type="button" aria-haspopup="menu">
                <span class="flex items-center justify-center gap-1 leading-none">
                    <span>{label}</span>
                    <span class="text-[.58rem] text-[#cdb573]" aria-hidden="true">"◆"</span>
                </span>
            </button>
            <div class="toph-nav-menu absolute left-1/2 top-full z-40 w-[220px] justify-items-center pt-5" role="menu">
                {links}
            </div>
        </div>
    }
    .into_any()
}

pub fn site_header(ctx: &ViewCtx) -> AnyView {
    let home_href = ctx.path(&Page::Home);
    let game_items = vec![
        ("Home.newsTitle", format!("{}#noticias", home_href)),
        (
            "Navigation.about",
            format!("{}#sobre", ctx.path(&Page::Game)),
        ),
        ("Navigation.characters", ctx.path(&Page::Characters)),
        ("Navigation.skills", ctx.path(&Page::Skills)),
    ];
    let shop_items = vec![
        ("Navigation.trade", ctx.path(&Page::Trade)),
        ("Navigation.shop", ctx.path(&Page::Shop)),
    ];
    let home_current = if matches!(ctx.page, Page::Home) {
        "page"
    } else {
        "false"
    };
    let realms_current = if matches!(ctx.page, Page::Realms) {
        "page"
    } else {
        "false"
    };
    let download_current = if matches!(ctx.page, Page::Download) {
        "page"
    } else {
        "false"
    };
    let community_current = if matches!(ctx.page, Page::Community) {
        "page"
    } else {
        "false"
    };
    view! {
        <header class="absolute inset-x-0 top-0 z-30 pt-[max(.5rem,env(safe-area-inset-top))] max-[900px]:hidden">
            <nav class="grid grid-cols-[minmax(0,1fr)_clamp(126px,11vw,168px)_minmax(0,1fr)] items-center" aria-label=ctx.t("Navigation.mainAria")>
                <div class="flex min-w-0 items-center justify-end gap-2">
                    <a class=NAV_ITEM href=home_href.clone() aria-current=home_current>{ctx.t("Navigation.home")}</a>
                    {nav_dropdown(ctx, ctx.t("Navigation.game"), game_items)}
                    <a class=NAV_ITEM href=ctx.path(&Page::Realms) aria-current=realms_current>{ctx.t("Navigation.realms")}</a>
                </div>
                <a class="justify-self-center" href=home_href aria-label=ctx.t("Navigation.homeAria")>
                    <img class="size-[clamp(78px,10svh,100px)]" src="/media/branding/t.svg" alt="" width="480" height="480" />
                </a>
                <div class="flex min-w-0 items-center gap-2">
                    <a class=NAV_ITEM href=ctx.path(&Page::Download) aria-current=download_current>{ctx.t("Navigation.download")}</a>
                    <a class=NAV_ITEM href=ctx.path(&Page::Community) aria-current=community_current>{ctx.t("Navigation.community")}</a>
                    {nav_dropdown(ctx, ctx.t("Navigation.shop"), shop_items)}
                </div>
            </nav>
        </header>
    }
    .into_any()
}

pub fn mobile_navigation(ctx: &ViewCtx, in_account: bool) -> AnyView {
    let home_href = ctx.path(&Page::Home);
    let navigation_items = vec![
        ("Navigation.home", home_href.clone(), true),
        ("Home.newsTitle", format!("{home_href}#noticias"), false),
        ("Navigation.aboutGame", ctx.path(&Page::Game), false),
        ("Navigation.characters", ctx.path(&Page::Characters), false),
        ("Navigation.skills", ctx.path(&Page::Skills), false),
        ("Navigation.realms", ctx.path(&Page::Realms), false),
        ("Navigation.download", ctx.path(&Page::Download), false),
        ("Navigation.community", ctx.path(&Page::Community), false),
        ("Navigation.trade", ctx.path(&Page::Trade), false),
        ("Navigation.shop", ctx.path(&Page::Shop), false),
    ];
    let links = navigation_items
        .into_iter()
        .map(|(key, href, span_two)| {
            let class = if span_two {
                "toph-nav-item toph-mobile-sheet__link col-span-2"
            } else {
                "toph-nav-item toph-mobile-sheet__link"
            };
            let label = ctx.t(key);
            view! {
                <a class=class href=href data-mobile-close="true">{label}</a>
            }
        })
        .collect_view();
    let trigger_class = if in_account {
        "toph-mobile-nav__trigger pointer-events-auto toph-mobile-nav__trigger--inline"
    } else {
        "toph-mobile-nav__trigger pointer-events-auto"
    };
    let wrapper_class = if in_account {
        Some("relative z-[60] hidden max-[941px]:flex")
    } else {
        None
    };
    let sheet_links = if in_account {
        empty_view()
    } else {
        view! {
            <div class="mt-3 grid grid-cols-2 gap-1">
                {session_links(ctx, true)}
            </div>
        }
        .into_any()
    };
    let inner = view! {
        <button class=trigger_class type="button" aria-label=ctx.t("Navigation.open")
            aria-controls="mobile-navigation-sheet" aria-expanded="false" data-mobile-open="true">
            <span aria-hidden="true"></span>
            <span aria-hidden="true"></span>
            <span aria-hidden="true"></span>
        </button>
        <div class="pointer-events-auto fixed inset-0 z-[70] hidden" data-mobile-sheet="true" hidden>
            <button class="toph-mobile-sheet__backdrop" type="button" aria-label=ctx.t("Navigation.close") data-mobile-close="true"></button>
            <section class="toph-mobile-sheet" id="mobile-navigation-sheet" role="dialog" aria-modal="true" aria-labelledby="mobile-navigation-title">
                <div class="toph-mobile-sheet__drag-handle" aria-hidden="true"><span></span></div>
                <div class="flex shrink-0 items-center justify-between gap-4 px-5 pb-3 pt-1">
                    <div>
                        <p class="text-[.56rem] uppercase tracking-[.2em] text-[#88d2a8]">{ctx.t("Navigation.chooseDestination")}</p>
                        <h2 class="mt-1 font-toph text-xl text-[#f4edd6]" id="mobile-navigation-title">{ctx.t("Navigation.navigation")}</h2>
                    </div>
                    <button class="toph-nav-item toph-mobile-sheet__close" type="button" data-mobile-close="true">{ctx.t("Navigation.closeButton")}</button>
                </div>
                <nav class="min-h-0 overflow-y-auto px-3 pb-[max(1.25rem,env(safe-area-inset-bottom))]" aria-label=ctx.t("Navigation.mobileAria")>
                    <div class="grid grid-cols-2 gap-1">{links}</div>
                    <div class="my-3 h-px bg-[linear-gradient(90deg,transparent,#c9b271,transparent)]" aria-hidden="true"></div>
                    {locale_switcher(ctx, true)}
                    {sheet_links}
                </nav>
            </section>
        </div>
    };
    match wrapper_class {
        Some(class) => view! { <div class=class>{inner}</div> }.into_any(),
        None => inner.into_any(),
    }
}

pub fn floating_navigation(ctx: &ViewCtx) -> AnyView {
    if matches!(ctx.page, Page::Account | Page::Play) {
        return empty_view();
    }
    view! {
        <div class="absolute right-5 top-[max(1rem,env(safe-area-inset-top))] z-[60] hidden max-[900px]:block">
            {mobile_navigation(ctx, false)}
        </div>
    }
    .into_any()
}

fn social_icon(network: &str) -> AnyView {
    match network {
        "YouTube" => view! {
            <svg aria-hidden="true" viewBox="0 0 24 24"><path fill="currentColor" d="M23.5 6.2a3 3 0 0 0-2.1-2.1C19.5 3.6 12 3.6 12 3.6s-7.5 0-9.4.5A3 3 0 0 0 .5 6.2 31 31 0 0 0 0 12a31 31 0 0 0 .5 5.8 3 3 0 0 0 2.1 2.1c1.9.5 9.4.5 9.4.5s7.5 0 9.4-.5a3 3 0 0 0 2.1-2.1A31 31 0 0 0 24 12a31 31 0 0 0-.5-5.8ZM9.6 15.6V8.4L15.8 12l-6.2 3.6Z" /></svg>
        }.into_any(),
        "Instagram" => view! {
            <svg aria-hidden="true" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="1.8"><rect x="3" y="3" width="18" height="18" rx="5" /><circle cx="12" cy="12" r="4" /><circle cx="17.5" cy="6.5" r="1" fill="currentColor" stroke="none" /></svg>
        }.into_any(),
        "X" => view! {
            <svg aria-hidden="true" viewBox="0 0 24 24"><path fill="currentColor" d="M18.9 2H22l-6.8 7.8L23.2 22H17l-4.9-6.4L6.5 22H3.3l7.3-8.4L2.9 2h6.4l4.4 5.8L18.9 2Zm-1.1 17.8h1.7L8.4 4H6.6l11.2 15.8Z" /></svg>
        }.into_any(),
        _ => view! {
            <svg aria-hidden="true" viewBox="0 0 24 24"><path fill="currentColor" d="M19.5 5.3A18 18 0 0 0 15.4 4l-.5 1a15 15 0 0 0-5.8 0l-.5-1a18 18 0 0 0-4.1 1.3C1.9 9.2 1.2 13 1.6 16.8A17 17 0 0 0 6.7 19l1.2-1.7c-.7-.3-1.4-.6-2-1l.5-.4a13.5 13.5 0 0 0 11.2 0l.5.4c-.6.4-1.3.7-2 1l1.2 1.7a17 17 0 0 0 5.1-2.2c.5-4.4-.8-8.2-2.9-11.5ZM8.7 14.7c-1.1 0-2-1-2-2.3s.9-2.3 2-2.3 2 1 2 2.3-.9 2.3-2 2.3Zm6.6 0c-1.1 0-2-1-2-2.3s.9-2.3 2-2.3 2 1 2 2.3-.9 2.3-2 2.3Z" /></svg>
        }.into_any(),
    }
}

pub fn site_footer(ctx: &ViewCtx) -> AnyView {
    let home_href = ctx.path(&Page::Home);
    let explore = [
        ("Navigation.game", ctx.path(&Page::Game)),
        ("Navigation.characters", ctx.path(&Page::Characters)),
        ("Navigation.realms", ctx.path(&Page::Realms)),
        ("Home.newsTitle", format!("{home_href}#noticias")),
        ("Navigation.community", ctx.path(&Page::Community)),
        ("Navigation.download", ctx.path(&Page::Download)),
    ];
    let explore_links = explore
        .into_iter()
        .map(|(key, href)| {
            let label = ctx.t(key);
            view! { <a class="grid min-h-11 place-items-center hover:text-jade-light" href=href>{label}</a> }
        })
        .collect_view();
    let socials = ["Discord", "YouTube", "Instagram", "X"]
        .into_iter()
        .map(|network| {
            let title = ctx.tf("Footer.comingSoon", &[("network", network)]);
            let title_attr = title.clone();
            view! {
                <span class="grid size-8 place-items-center text-[#bcd1c3] [&_svg]:size-5" title=title_attr>
                    <span class="sr-only">{title}</span>
                    {social_icon(network)}
                </span>
            }
        })
        .collect_view();
    let year = Utc::now().year();
    view! {
        <footer class="portal-footer">
            <div class="flex w-full max-w-5xl items-center justify-center gap-3">
                <span class="footer-rail" aria-hidden="true"></span>
                <a class="w-[clamp(132px,15vw,194px)] shrink-0" href=home_href aria-label=ctx.t("Navigation.homeAria")>
                    <img class="h-auto w-full" src="/media/branding/toph.svg" alt="Toph" width="1200" height="480" />
                </a>
                <span class="footer-rail -scale-x-100" aria-hidden="true"></span>
            </div>
            <nav class="grid grid-cols-2 gap-x-5 font-display text-sm font-semibold tracking-wider sm:flex sm:flex-wrap sm:justify-center sm:gap-x-8" aria-label=ctx.t("Footer.navigationAria")>
                {explore_links}
            </nav>
            {account_links(ctx)}
            <div class="mt-3 flex w-full max-w-5xl flex-wrap items-center justify-between gap-2 border-t border-ancient-gold/35 pt-4 text-base text-mist max-[700px]:flex-col">
                <p>{format!("© {year} Toph")}</p>
                <p>{ctx.t("Footer.reconstruction")}</p>
                <div class="flex shrink-0 items-center gap-2" aria-label=ctx.t("Footer.socialAria")>
                    {socials}
                </div>
            </div>
        </footer>
    }
    .into_any()
}

pub fn section_title_plaque(
    title: String,
    title_id: Option<&str>,
    description: Option<String>,
) -> AnyView {
    let id_attr = title_id.unwrap_or("").to_string();
    view! {
        <header class="mx-auto w-full max-w-[1220px] text-center">
            <div class="mx-auto flex w-full items-center justify-center overflow-hidden">
                <div class="min-w-0 flex-1">
                    <img class="h-auto w-full object-contain object-right" src="/media/controls/rail.svg" alt="" width="900" height="92" aria-hidden="true" />
                </div>
                <div class="toph-plaque z-10 -mx-1 h-[clamp(66px,8vw,96px)] w-[clamp(250px,34vw,430px)] shrink-0">
                    <div class="absolute inset-x-[17%] inset-y-[20%] flex items-center justify-center [text-shadow:0_2px_4px_#010d0b,0_0_10px_#010d0b]">
                        <h2 id=id_attr class="font-display text-[clamp(.92rem,1.75vw,1.45rem)] font-semibold uppercase leading-none tracking-[.04em] text-[#f8f1d7]">{title}</h2>
                    </div>
                </div>
                <div class="min-w-0 flex-1">
                    <img class="h-auto w-full -scale-x-100 object-contain object-right" src="/media/controls/rail.svg" alt="" width="900" height="92" aria-hidden="true" />
                </div>
            </div>
            {description.map(|text| view! {
                <p class="mx-auto mt-1 max-w-3xl text-balance px-5 text-lg font-medium leading-7 text-[#f4f1e5] [text-shadow:0_2px_4px_#021713,0_0_10px_#021713]">{text}</p>
            })}
        </header>
    }
    .into_any()
}

pub fn portal_page(ctx: &ViewCtx, scene: &'static str, body: AnyView) -> AnyView {
    view! {
        <div class="toph-page" data-scene=scene>
            {site_header(ctx)}
            <main class="portal-content">{body}</main>
            {site_footer(ctx)}
            {floating_navigation(ctx)}
        </div>
    }
    .into_any()
}

pub fn portal_intro(
    ctx: &ViewCtx,
    kicker: String,
    title: String,
    description: String,
    actions: AnyView,
) -> AnyView {
    let _ = ctx;
    view! {
        <header class="portal-intro">
            <p class="portal-kicker">{kicker}</p>
            <h1 class="toph-page-heading">{title}</h1>
            <p class="mx-auto max-w-2xl text-balance text-[clamp(1.125rem,1.6vw,1.4rem)] leading-relaxed">{description}</p>
            {actions}
        </header>
    }
    .into_any()
}

pub fn alert(kind: &str, text: String, role: &'static str) -> AnyView {
    view! {
        <p class=alert_class(kind) role=role>{text}</p>
    }
    .into_any()
}

pub fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn render_document(state: &AppState, ctx: &ViewCtx, seo: Seo, body: AnyView) -> Response {
    let mut alternates = String::new();
    for item in Locale::ALL {
        let href = format!("{}{}", state.site_url, ctx.switch_path(item));
        alternates.push_str(&format!(
            "<link rel=\"alternate\" hreflang=\"{}\" href=\"{}\" />",
            item.html_lang(),
            escape_html(&href)
        ));
    }
    let default_href = format!("{}{}", state.site_url, ctx.switch_path(Locale::Pt));
    let og_locale = ctx.locale.html_lang().replace('-', "_");
    let other_locales = Locale::ALL
        .iter()
        .filter(|item| **item != ctx.locale)
        .map(|item| item.html_lang().replace('-', "_"))
        .collect::<Vec<_>>()
        .join(",");
    let robots = if seo.index {
        "<meta name=\"robots\" content=\"index, follow, max-image-preview:large\" />"
    } else {
        "<meta name=\"robots\" content=\"noindex, nofollow, noarchive\" />"
    };
    let title = escape_html(&seo.title);
    let description = escape_html(&seo.description);
    let canonical = escape_html(&seo.canonical);
    let social_image = escape_html(&format!("{}/media/social/solmar.jpg", state.site_url));
    let head = format!(
        "<meta charset=\"utf-8\" />\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1, viewport-fit=cover\" />\
         <meta name=\"color-scheme\" content=\"dark\" />\
         <meta name=\"theme-color\" content=\"#041d19\" />\
         <title>{title}</title>\
         <meta name=\"description\" content=\"{description}\" />\
         <link rel=\"canonical\" href=\"{canonical}\" />\
         {alternates}\
         <link rel=\"alternate\" hreflang=\"x-default\" href=\"{}\" />\
         {robots}\
         <meta property=\"og:site_name\" content=\"Toph\" />\
         <meta property=\"og:type\" content=\"website\" />\
         <meta property=\"og:locale\" content=\"{og_locale}\" />\
         <meta property=\"og:locale:alternate\" content=\"{}\" />\
         <meta property=\"og:url\" content=\"{canonical}\" />\
         <meta property=\"og:title\" content=\"{title}\" />\
         <meta property=\"og:description\" content=\"{description}\" />\
         <meta property=\"og:image\" content=\"{social_image}\" />\
         <meta name=\"twitter:card\" content=\"summary_large_image\" />\
         <meta name=\"twitter:title\" content=\"{title}\" />\
         <meta name=\"twitter:description\" content=\"{description}\" />\
         <link rel=\"manifest\" href=\"/manifest.webmanifest\" />\
         <link rel=\"icon\" type=\"image/png\" sizes=\"48x48\" href=\"/icons/tab-48.png\" />\
         <link rel=\"icon\" type=\"image/svg+xml\" href=\"/media/branding/t.svg\" />\
         <link rel=\"apple-touch-icon\" href=\"/icons/touch-180.png\" />\
         <link rel=\"preload\" href=\"/fonts/cinzel.woff2\" as=\"font\" type=\"font/woff2\" crossorigin=\"anonymous\" />\
         <link rel=\"preload\" href=\"/fonts/crimson-pro.woff2\" as=\"font\" type=\"font/woff2\" crossorigin=\"anonymous\" />\
         <link rel=\"stylesheet\" href=\"/site.css\" />",
        escape_html(&default_href),
        escape_html(&other_locales),
    );
    let body_html = body.to_html();
    let html = format!(
        "<!DOCTYPE html><html lang=\"{}\" data-scroll-behavior=\"smooth\"><head>{head}</head><body>{body_html}<span class=\"jade-cursor\" data-interactive=\"false\" data-visible=\"false\" aria-hidden=\"true\"><span class=\"jade-cursor__crystal\"></span></span><script src=\"/site.js\" defer></script></body></html>",
        ctx.locale.html_lang()
    );
    let mut response = Html(html).into_response();
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("private, no-store"),
    );
    response
}

pub fn html_response(html: String, status: StatusCode) -> Response {
    let mut response = Html(html).into_response();
    *response.status_mut() = status;
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

pub fn not_found_page(ctx: Option<&ViewCtx>) -> Response {
    let title = "Página não encontrada";
    let body = match ctx {
        Some(ctx) => view! {
            <div class="toph-page" data-scene="solmar">
                {site_header(ctx)}
                <main class="portal-content">
                    <header class="portal-intro">
                        <p class="portal-kicker">"404"</p>
                        <h1 class="toph-page-heading">"Esta passagem não existe."</h1>
                        <p class="mx-auto max-w-2xl text-balance text-[clamp(1.125rem,1.6vw,1.4rem)] leading-relaxed">
                            "O endereço pode ter mudado com a nova versão do portal em Rust."
                        </p>
                        <div class="portal-actions">
                            <a class=button_class("primary", true) href=ctx.path(&Page::Home)>{ctx.t("Navigation.home")}</a>
                        </div>
                    </header>
                </main>
                {site_footer(ctx)}
                {floating_navigation(ctx)}
            </div>
        }.into_any(),
        None => view! {
            <div class="toph-page" data-scene="solmar">
                <main class="portal-content">
                    <header class="portal-intro">
                        <p class="portal-kicker">"404"</p>
                        <h1 class="toph-page-heading">"Página não encontrada"</h1>
                        <div class="portal-actions">
                            <a class=button_class("primary", true) href="/pt">"Ir para o início"</a>
                        </div>
                    </header>
                </main>
            </div>
        }.into_any(),
    };
    let locale = ctx.map(|c| c.locale).unwrap_or(Locale::Pt);
    let seo = Seo {
        title: format!("{title} | Toph"),
        description: "Página não encontrada no portal do Toph.".into(),
        canonical: String::new(),
        index: false,
    };
    let html = view! {
        <html lang=locale.html_lang()>
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <title>{seo.title}</title>
                <meta name="robots" content="noindex, nofollow" />
                <link rel="stylesheet" href="/site.css" />
            </head>
            <body>{body}<script src="/site.js" defer></script></body>
        </html>
    }
    .to_html();
    html_response(format!("<!DOCTYPE html>{html}"), StatusCode::NOT_FOUND)
}

pub fn query_map(uri_query: Option<&str>) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let Some(query) = uri_query else { return map };
    for pair in query.split('&') {
        let Some((key, value)) = pair.split_once('=') else {
            continue;
        };
        let key = urlencoding::decode(key)
            .map(|c| c.into_owned())
            .unwrap_or_else(|_| key.to_string());
        let value = urlencoding::decode(&value.replace('+', " "))
            .map(|c| c.into_owned())
            .unwrap_or_else(|_| value.to_string());
        map.insert(key, value);
    }
    map
}

#[allow(clippy::unit_arg)]
pub fn empty_view() -> AnyView {
    view! { <></> }.into_any()
}

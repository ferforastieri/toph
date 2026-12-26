use crate::api::AccountPermissions;
use leptos::prelude::*;

use crate::api::{Account, Character, ClientRelease, GameServer, format_bytes};
use crate::i18n::{CLASS_IDS, Page, class_id_or_warrior};
use crate::view::{
    HudCharacter, ViewCtx, account_links, alert_class, button_class, character_hud, class_crest,
    empty_view, locale_switcher, mobile_navigation, prestige_tier_for_level,
};

pub struct AccountView {
    pub account: Account,
    pub characters: Vec<Character>,
    pub servers: Vec<GameServer>,
    pub release: Option<ClientRelease>,
    pub selected_id: Option<String>,
    pub creating: bool,
    pub class_choice: Option<String>,
    pub message: Option<(String, String)>,
}

pub fn account_page(ctx: &ViewCtx, data: &AccountView) -> AnyView {
    let locale = ctx.locale;
    let account_path = ctx.path(&Page::Account);
    let home_href = ctx.path(&Page::Home);
    let _ = account_links;
    let nav_links = [
        ("Navigation.game", ctx.path(&Page::Game)),
        ("Navigation.characters", ctx.path(&Page::Characters)),
        ("Navigation.realms", ctx.path(&Page::Realms)),
        ("Navigation.shop", ctx.path(&Page::Shop)),
        ("Navigation.trade", ctx.path(&Page::Trade)),
        ("Navigation.community", ctx.path(&Page::Community)),
    ]
    .into_iter()
    .map(|(key, href)| {
        let label = ctx.t(key);
        view! { <a href=href>{label}</a> }
    })
    .collect_view();

    let values = &data.characters;
    let active = data
        .selected_id
        .as_ref()
        .and_then(|id| values.iter().find(|item| &item.id == id))
        .or_else(|| {
            values
                .iter()
                .find(|item| item.deletion_scheduled_at.is_none())
        })
        .or_else(|| values.first());
    let creating = active.is_none() || (data.creating && values.len() < 4);
    let current_class = if creating {
        class_id_or_warrior(data.class_choice.as_deref().unwrap_or("warrior"))
    } else {
        active
            .map(|hero| hero.archetype.as_str())
            .unwrap_or("warrior")
    };

    let preview = if creating {
        let role = crate::MESSAGES.t(locale, &format!("Classes.items.{current_class}.role"));
        let name = crate::MESSAGES.t(locale, &format!("Classes.items.{current_class}.name"));
        let epithet = crate::MESSAGES.t(locale, &format!("Classes.items.{current_class}.epithet"));
        let description =
            crate::MESSAGES.t(locale, &format!("Classes.items.{current_class}.summary"));
        view! {
            <article class="acc-preview" aria-live="polite">
                {class_crest(current_class, "bronze", false, "acc-emblem", None)}
                <div>
                    <p class="acc-kicker">{role}</p>
                    <h2>{name}</h2>
                    <p class="acc-epithet">{epithet}</p>
                </div>
                <p class="acc-description">{description}</p>
            </article>
        }
        .into_any()
    } else if let Some(hero) = active {
        let hud_hero = HudCharacter::from(hero);
        let created = crate::i18n::format_date(&hero.created_at, locale, true);
        let created_label = ctx.tf("Characters.createdAt", &[("date", &created)]);
        view! {
            <article class="acc-preview" aria-live="polite">
                {character_hud(locale, &hud_hero)}
                <small>{created_label}</small>
            </article>
        }
        .into_any()
    } else {
        view! { <article class="acc-preview"></article> }.into_any()
    };

    let slots_label = ctx.tf("Characters.slots", &[("count", &values.len().to_string())]);
    let heading = if creating {
        ctx.t("Characters.create")
    } else {
        ctx.t("Characters.title")
    };
    let message_block = data.message.as_ref().map(|(kind, text)| {
        view! { <p class=alert_class(kind) role="status">{text.clone()}</p> }
    });

    let panel_body = if creating {
        let class_options = CLASS_IDS
            .iter()
            .map(|id| {
                let label = crate::MESSAGES.t(locale, &format!("Classes.items.{id}.name"));
                let href = format!("{account_path}?novo=1&classe={id}");
                let pressed = if *id == current_class {
                    "true"
                } else {
                    "false"
                };
                let crest = format!("/media/classes/{id}.svg");
                view! {
                    <a class="toph-choice" href=href aria-pressed=pressed>
                        <img src=crest alt="" width="400" height="400" />
                        <span>{label}</span>
                    </a>
                }
            })
            .collect_view();
        let male_checked = true;
        let back_link = active.map(|hero| {
            let href = format!("{account_path}?char={}", hero.id);
            let label = format!("← {}", ctx.t("Characters.title"));
            view! { <a class="acc-link" href=href>{label}</a> }
        });
        let create_label = ctx.t("Characters.create");
        let name_label = ctx.t("Characters.name");
        let gender_label = ctx.t("Characters.gender");
        let male_label = ctx.t("Characters.male");
        let female_label = ctx.t("Characters.female");
        let aria = ctx.t("Classes.chooseAria");
        let submit_class = button_class("primary", false);
        view! {
            <form class="acc-creator" method="post" action="/actions/characters">
                <input type="hidden" name="archetype" value=current_class />
                <fieldset>
                    <legend>{aria}</legend>
                    <div class="acc-classes">{class_options}</div>
                </fieldset>
                <div class="acc-fields">
                    <label class="acc-field">
                        {name_label}
                        <input class="toph-field" name="name" minlength="3" maxlength="24" pattern="[A-Za-zÀ-ÿ0-9]+" autocomplete="off" required="required" />
                    </label>
                    <fieldset>
                        <legend>{gender_label}</legend>
                        <div class="acc-gender">
                            <label class="toph-choice">
                                <input class="sr-only" type="radio" name="gender" value="male" checked=male_checked />
                                {male_label}
                            </label>
                            <label class="toph-choice">
                                <input class="sr-only" type="radio" name="gender" value="female" />
                                {female_label}
                            </label>
                        </div>
                    </fieldset>
                </div>
                <button class=submit_class type="submit">{create_label}</button>
                {back_link}
            </form>
        }
        .into_any()
    } else if let Some(hero) = active {
        let roster = values
            .iter()
            .map(|item| {
                let selected = item.id == hero.id;
                let pressed = if selected { "true" } else { "false" };
                let crest = class_crest(
                    &item.archetype,
                    prestige_tier_for_level(item.level).id,
                    false,
                    "size-16",
                    None,
                );
                let class_name = crate::MESSAGES.t(locale, &format!("Classes.items.{}.name", class_id_or_warrior(&item.archetype)));
                let status = match &item.deletion_scheduled_at {
                    Some(date) => {
                        let formatted = crate::i18n::format_date(date, locale, true);
                        ctx.tf("Characters.blocked", &[("date", &formatted)])
                    }
                    None => ctx.tf("Characters.level", &[("level", &item.level.to_string())]),
                };
                view! {
                    <form method="get" action=account_path.clone()>
                        <button type="submit" name="char" value=item.id.clone() aria-pressed=pressed class="toph-choice">
                            {crest}
                            <span>
                                <strong>{item.name.clone()}</strong>
                                {class_name}
                            </span>
                            <span>{status}</span>
                        </button>
                    </form>
                }
            })
            .collect_view();
        let new_traveler = (values.len() < 4).then(|| {
            let href = format!("{account_path}?novo=1");
            view! {
                <a class="acc-link" href=href>{format!("+ {}", ctx.t("Characters.newTraveler"))}</a>
            }
        });
        let actions_block = if hero.deletion_scheduled_at.is_some() {
            let restore_action = format!("/actions/characters/{}/restore", hero.id);
            let label = ctx.t("Characters.cancelDeletion");
            view! {
                <form method="post" action=restore_action>
                    <button class=button_class("primary", false) type="submit">{label}</button>
                </form>
            }
            .into_any()
        } else {
            let available: Vec<&GameServer> = data
                .servers
                .iter()
                .filter(|server| server.available)
                .collect();
            let play_block = if available.is_empty() {
                view! { <p role="status">{ctx.t("Play.maintenance")}</p> }.into_any()
            } else {
                let options = available
                    .iter()
                    .map(|server| {
                        let label = format!("{} · {}", server.name, server.region);
                        view! { <option value=server.id.clone()>{label}</option> }
                    })
                    .collect_view();
                let play_href = ctx.path(&Page::Play);
                let server_label = ctx.t("Play.server");
                let play_action = ctx.t("Play.action");
                view! {
                    <form class="acc-play" method="get" action=play_href>
                        <input type="hidden" name="character" value=hero.id.clone() />
                        <label class="acc-field">
                            {server_label}
                            <select class="toph-field" name="server" required="required">
                                {options}
                            </select>
                        </label>
                        <button class=button_class("primary", false) type="submit">{play_action}</button>
                    </form>
                }
                .into_any()
            };
            let delete_action = format!("/actions/characters/{}/delete", hero.id);
            let confirm_label = ctx.tf("Characters.confirmName", &[("name", &hero.name)]);
            let danger_label = ctx.t("Characters.deleteInSevenDays");
            view! {
                {play_block}
                <details class="acc-danger">
                    <summary>{ctx.t("Characters.scheduleDeletion")}</summary>
                    <form method="post" action=delete_action>
                        <label class="acc-field">
                            {confirm_label}
                            <input class="toph-field" name="confirmation" required="required" />
                        </label>
                        <button class=button_class("danger", false) type="submit">{danger_label}</button>
                    </form>
                </details>
            }
            .into_any()
        };
        view! {
            <div class="acc-roster" role="group" aria-label=ctx.t("Play.character")>
                {roster}
                {new_traveler}
            </div>
            {actions_block}
        }
        .into_any()
    } else {
        empty_view()
    };

    let online_count = data
        .servers
        .iter()
        .filter(|server| server.available)
        .count();
    let online_label = ctx.tf("Client.online", &[("count", &online_count.to_string())]);
    let configured_label = ctx.tp("Client.configured", "count", data.servers.len() as i64, &[]);
    let release_text = match &data.release {
        Some(release) => format!(
            "{} · {}",
            release.version.chars().take(8).collect::<String>(),
            format_bytes(release.total_size)
        ),
        None => ctx.t("Client.preparing"),
    };
    let admin_link = data.account.is_admin().then(|| {
        let href = ctx.path(&Page::Admin);
        view! {
            <a class="acc-link" href=href>{format!("{} →", ctx.t("Client.openAdmin"))}</a>
        }
    });
    let download_label = format!("{} ↓", ctx.t("Client.downloadWindows"));

    view! {
        <div class="acc-page">
            <header class="acc-bar">
                <div>
                    <a href=home_href aria-label=ctx.t("Navigation.homeAria")>
                        <img src="/media/branding/t.svg" width="68" height="68" class="size-14 sm:size-17" alt="Toph" />
                    </a>
                    <nav class="acc-links" aria-label=ctx.t("Navigation.mainAria")>{nav_links}</nav>
                    <div class="acc-user">
                        <span title=data.account.user_name.clone()>{data.account.user_name.clone()}</span>
                        <form method="post" action="/actions/logout">
                            <button type="submit">{ctx.t("Client.logout")}</button>
                        </form>
                    </div>
                    {mobile_navigation(ctx, true)}
                </div>
            </header>
            <main class="acc-content">
                <section id="personagens" aria-labelledby="characters-title" class="acc-stage">
                    {preview}
                    <div class="acc-panel">
                        <header class="acc-heading">
                            <h1 id="characters-title">{heading}</h1>
                            <span>{slots_label}</span>
                        </header>
                        {message_block}
                        {panel_body}
                    </div>
                </section>
            </main>
            <footer class="acc-footer">
                <details>
                    <summary>{ctx.t("Client.overviewAria")}</summary>
                    <dl>
                        <div><dt>{ctx.t("Client.account")}</dt><dd>{format!("{} · ID {}", data.account.user_name, data.account.account_id)}</dd></div>
                        <div><dt>{ctx.t("Client.realms")}</dt><dd>{format!("{online_label} · {configured_label}")}</dd></div>
                        <div><dt>{ctx.t("Client.alphaRelease")}</dt><dd>{release_text}</dd></div>
                        <div><dt>{ctx.t("Client.launcher")}</dt><dd><a href="/game/TophLauncher.exe" download="download">{download_label}</a></dd></div>
                        <div><dt>{ctx.t("Client.session")}</dt><dd>{ctx.t("Client.sessionDescription")}</dd></div>
                    </dl>
                </details>
                {admin_link}
                <div class="acc-languages">{locale_switcher(ctx, true)}</div>
            </footer>
        </div>
    }
    .into_any()
}

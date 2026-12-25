use leptos::prelude::*;

use crate::api::{
    Account, AdminAccountPage, AdminAudit, AdminOverview, BALANCE_GROUPS, BALANCE_STAT_KEYS,
    BalanceResponse, Character, GameServer, NewsArticle, NewsPage,
};
use crate::i18n::{CLASS_IDS, Locale, Page, class_id_or_warrior, format_date};
use crate::view::{
    ViewCtx, alert_class, button_class, floating_navigation, site_footer, site_header,
};

pub struct AdminView {
    pub account: Account,
    pub overview: Option<AdminOverview>,
    pub accounts: Option<AdminAccountPage>,
    pub account_query: String,
    pub account_page: u32,
    pub selected_account: Option<i64>,
    pub selected_characters: Option<Vec<Character>>,
    pub audit: Option<Vec<AdminAudit>>,
    pub servers: Vec<GameServer>,
    pub balance: Option<BalanceResponse>,
    pub balance_class: String,
    pub news_locale: Locale,
    pub news: Option<NewsPage>,
    pub editing_news: Option<NewsArticle>,
    pub message: Option<(String, String)>,
}

pub fn admin_page(ctx: &ViewCtx, data: &AdminView) -> AnyView {
    let locale = ctx.locale;
    let admin_path = ctx.path(&Page::Admin);
    let compact_button = "!min-h-12 !min-w-[140px] !px-7";
    let stat_class = "jade-card flex min-h-[132px] flex-col justify-between";

    let message_block = data.message.as_ref().map(|(kind, text)| {
        view! { <p class=alert_class(kind) role="status">{text.clone()}</p> }
    });

    let overview = data.overview.as_ref();
    let accounts_count = overview
        .map(|value| value.accounts.to_string())
        .unwrap_or_else(|| "-".into());
    let characters_count = overview
        .map(|value| value.characters.to_string())
        .unwrap_or_else(|| "-".into());
    let realms_count = overview
        .map(|value| format!("{}/{}", value.available_servers, value.total_servers))
        .unwrap_or_else(|| "-".into());
    let release_text = overview
        .and_then(|value| value.release.as_ref())
        .map(|release| release.version.chars().take(8).collect::<String>())
        .unwrap_or_else(|| ctx.t("Admin.noRelease"));

    // ----- balance editor -----
    let balance_class = class_id_or_warrior(&data.balance_class);
    let balance_class_links = CLASS_IDS
        .iter()
        .map(|id| {
            let name = crate::MESSAGES.t(locale, &format!("Classes.items.{id}.name"));
            let href = format!("{admin_path}?balanceClass={id}#balance-editor");
            let active = if *id == balance_class { "true" } else { "false" };
            view! {
                <a class="toph-choice grid min-h-10 place-items-center px-2 text-xs" href=href aria-pressed=active>{name}</a>
            }
        })
        .collect_view();
    let balance_editor = match (
        data.balance.as_ref(),
        data.balance
            .as_ref()
            .and_then(|balance| balance.classes.get(balance_class)),
    ) {
        (Some(balance), Some(profile)) => {
            let mut groups = Vec::new();
            for (group_name, fields) in BALANCE_GROUPS.iter() {
                let mut rows = Vec::new();
                for key in fields.iter().filter(|key| !key.is_empty()) {
                    let label_key = format!("Balance.stats.{key}");
                    let label = if crate::MESSAGES.has(locale, &label_key) {
                        ctx.t(&label_key)
                    } else {
                        (*key).to_string()
                    };
                    let value = profile.stats.get(*key).copied().unwrap_or(0);
                    let min = balance.min.get(*key).copied().unwrap_or(0);
                    let max = balance.max.get(*key).copied().unwrap_or(1_000_000);
                    let input_name = format!("stat_{key}");
                    rows.push(view! {
                        <label class="my-2 grid grid-cols-[1fr_6rem] items-center gap-2">
                            <span>{label}</span>
                            <input class="toph-field" type="number" name=input_name required="required"
                                min=min.to_string() max=max.to_string() value=value.to_string() />
                        </label>
                    });
                }
                let legend = ctx.t(&format!("Balance.{group_name}"));
                groups.push(view! {
                    <fieldset class="min-w-0 border-t border-ancient-gold/50">
                        <legend class="pr-3 text-xl text-ancient-gold">{legend}</legend>
                        {rows.into_iter().collect_view()}
                    </fieldset>
                });
            }
            let action = format!("/actions/admin/balance/{balance_class}");
            let revision = profile.revision.to_string();
            let save_label = ctx.t("Balance.save");
            let reason_label = ctx.t("Balance.reason");
            let hint = ctx.t("Balance.hint");
            let reload = ctx.t("Balance.reload");
            let reload_href = format!("{admin_path}?balanceClass={balance_class}#balance-editor");
            view! {
                <p class="my-4 text-mist">{hint}</p>
                <div class="mb-4 grid grid-cols-9 gap-2 max-[1050px]:grid-cols-3" role="group" aria-label=ctx.t("Balance.class")>
                    {balance_class_links}
                </div>
                <form method="post" action=action>
                    <input type="hidden" name="revision" value=revision />
                    <div class="grid gap-5 lg:grid-cols-2">{groups.into_iter().collect_view()}</div>
                    <label class="my-4 grid gap-2">
                        {reason_label}
                        <input class="toph-field" name="reason" minlength="3" required="required" maxlength="160" />
                    </label>
                    <div class="flex flex-wrap gap-2">
                        <button class=button_class("primary", false) type="submit">{save_label}</button>
                        <a class=format!("{} {}", button_class("secondary", false), compact_button) href=reload_href>{reload}</a>
                    </div>
                </form>
            }
            .into_any()
        }
        _ => {
            let reload = ctx.t("Balance.reload");
            let reload_href = format!("{admin_path}#balance-editor");
            view! {
                <p class="my-4 text-mist">{ctx.t("Balance.hint")}</p>
                <a class=button_class("secondary", false) href=reload_href>{reload}</a>
            }
            .into_any()
        }
    };

    // ----- news editor -----
    let locale_tabs = Locale::ALL
        .iter()
        .map(|item| {
            let name = match item {
                Locale::Pt => "Português",
                Locale::En => "English",
                Locale::Es => "Español",
            };
            let href = format!("{admin_path}?newsLocale={}#news-editor", item.code());
            let active = if *item == data.news_locale { "true" } else { "false" };
            view! { <a class="toph-choice grid min-h-10 place-items-center px-3 text-sm" href=href aria-pressed=active>{name}</a> }
        })
        .collect_view();
    let editing = data.editing_news.as_ref();
    let form_action = match editing {
        Some(article) => format!("/actions/admin/news/{}", article.id),
        None => "/actions/admin/news".into(),
    };
    let title_val = editing
        .map(|article| article.title.clone())
        .unwrap_or_default();
    let category_val = editing
        .map(|article| article.category.clone())
        .unwrap_or_default();
    let body_val = editing
        .map(|article| article.body.clone())
        .unwrap_or_default();
    let scene_val = editing
        .map(|article| article.scene.clone())
        .unwrap_or_else(|| "solmar".into());
    let scene_options = ["solmar", "aurora", "corsaria", "serena"]
        .into_iter()
        .map(|scene| {
            let selected = scene == scene_val;
            view! { <option value=scene selected=selected>{scene}</option> }
        })
        .collect_view();
    let news_list = match &data.news {
        Some(page) if !page.items.is_empty() => page
            .items
            .iter()
            .map(|item| {
                let date = format_date(&item.published_at, locale, true);
                let edit_href = format!("{admin_path}?newsLocale={}&editNews={}#news-editor", item.locale, item.id);
                let delete_action = format!("/actions/admin/news/{}/delete", item.id);
                let confirm = ctx.tf("News.confirm", &[("title", &item.title)]);
                view! {
                    <article class="border-t border-ancient-gold/50 pt-4 text-left wrap-anywhere">
                        <p class="text-sm font-medium text-jade-light">{format!("{} · {}", item.category, date)}</p>
                        <h3 class="mt-2 font-display text-xl leading-snug font-semibold text-[#fff3d0]">{item.title.clone()}</h3>
                        <div class="mt-2 flex flex-wrap gap-2">
                            <a class="toph-button toph-button--secondary !min-h-11 !min-w-[100px] !px-5 !py-2" href=edit_href>{ctx.t("News.edit")}</a>
                            <form method="post" action=delete_action data-confirm=confirm>
                                <input type="hidden" name="newsLocale" value=item.locale.clone() />
                                <button class="toph-button toph-button--danger !min-h-11 !min-w-[100px] !px-5 !py-2" type="submit">{ctx.t("News.remove")}</button>
                            </form>
                        </div>
                    </article>
                }
            })
            .collect_view()
            .into_any(),
        Some(_) => view! { <p role="status">{ctx.t("News.empty")}</p> }.into_any(),
        None => view! { <p role="alert">{ctx.t("News.error")}</p> }.into_any(),
    };
    let publish_label = ctx.t(if editing.is_some() {
        "News.save"
    } else {
        "News.publish"
    });
    let cancel_edit = editing.map(|_| {
        let href = format!("{admin_path}?newsLocale={}#news-editor", data.news_locale.code());
        view! { <a class="toph-button toph-button--secondary !min-h-12 !min-w-[140px] !px-7" href=href>{ctx.t("News.cancel")}</a> }
    });

    // ----- accounts table -----
    let accounts_block = match &data.accounts {
        Some(page) if !page.items.is_empty() => {
            let rows = page
                .items
                .iter()
                .map(|item| {
                    let role = crate::MESSAGES.t(locale, &format!("Admin.roles.{}", item.role));
                    let status = crate::MESSAGES.t(locale, &format!("Admin.statuses.{}", item.status));
                    let chars_href = format!("{admin_path}?conta={}#conta-personagens", item.account_id);
                    let action_form = if item.status == "Active" {
                        let suspend_action = format!("/actions/admin/accounts/{}/suspend", item.account_id);
                        view! {
                            <form class="flex flex-wrap items-center gap-2" method="post" action=suspend_action>
                                <input class="toph-field !min-h-11 !w-44" name="reason" placeholder=ctx.t("Admin.suspensionReason") required="required" minlength="3" />
                                <button class=format!("toph-button toph-button--danger {compact_button}") type="submit">{ctx.t("Admin.suspend")}</button>
                            </form>
                        }
                        .into_any()
                    } else {
                        let restore_action = format!("/actions/admin/accounts/{}/restore", item.account_id);
                        view! {
                            <form method="post" action=restore_action>
                                <button class=format!("toph-button toph-button--secondary {compact_button}") type="submit">{ctx.t("Admin.restore")}</button>
                            </form>
                        }
                        .into_any()
                    };
                    view! {
                        <tr class="border-t border-jade/20">
                            <td class="p-3">
                                <a class="text-left text-jade focus-visible:text-white" href=chars_href>
                                    {item.user_name.clone()}
                                    <small class="block text-mist">{format!("#{}", item.account_id)}</small>
                                </a>
                            </td>
                            <td class="p-3">{role}</td>
                            <td class="p-3">{status}</td>
                            <td class="p-3">{action_form}</td>
                        </tr>
                    }
                })
                .collect_view();
            let total_pages = if page.page_size > 0 {
                (page.total + page.page_size - 1) / page.page_size
            } else {
                1
            };
            let prev_url = format!(
                "{admin_path}?q={}&pagina={}#contas",
                urlencoding::encode(&data.account_query),
                data.account_page.saturating_sub(1).max(1)
            );
            let next_url = format!(
                "{admin_path}?q={}&pagina={}#contas",
                urlencoding::encode(&data.account_query),
                data.account_page + 1
            );
            let prev_disabled = data.account_page <= 1;
            let next_disabled = data.account_page as i64 >= total_pages;
            let page_label = ctx.tf("Admin.page", &[("page", &data.account_page.to_string())]);
            view! {
                <div class="overflow-x-auto">
                    <table class="w-full min-w-[760px] border-collapse text-left">
                        <thead class="text-xs uppercase tracking-[.12em] text-ancient-gold">
                            <tr>
                                <th class="p-3">{ctx.t("Admin.account")}</th>
                                <th class="p-3">{ctx.t("Admin.role")}</th>
                                <th class="p-3">{ctx.t("Admin.status")}</th>
                                <th class="p-3">{ctx.t("Admin.actions")}</th>
                            </tr>
                        </thead>
                        <tbody>{rows}</tbody>
                    </table>
                </div>
                <div class="mt-5 flex flex-wrap items-center justify-between gap-3">
                    {if prev_disabled {
                        view! { <span class=format!("toph-button toph-button--secondary {compact_button}") aria-disabled="true">{ctx.t("Admin.previous")}</span> }.into_any()
                    } else {
                        view! { <a class=format!("toph-button toph-button--secondary {compact_button}") href=prev_url>{ctx.t("Admin.previous")}</a> }.into_any()
                    }}
                    <span class="text-sm text-mist">{page_label}</span>
                    {if next_disabled {
                        view! { <span class=format!("toph-button toph-button--secondary {compact_button}") aria-disabled="true">{ctx.t("Admin.next")}</span> }.into_any()
                    } else {
                        view! { <a class=format!("toph-button toph-button--secondary {compact_button}") href=next_url>{ctx.t("Admin.next")}</a> }.into_any()
                    }}
                </div>
            }
            .into_any()
        }
        Some(_) => {
            view! { <p class="text-mist" role="status">{ctx.t("Admin.search")}: "—"</p> }.into_any()
        }
        None => view! { <p role="alert">{ctx.t("Admin.loadError")}</p> }.into_any(),
    };

    // ----- realms -----
    let server_cards = data
        .servers
        .iter()
        .map(|server| {
            let maintenance_action = format!("/actions/admin/realms/{}/maintenance", server.id);
            let status = if server.available {
                ctx.t("Admin.available")
            } else {
                server.maintenance_message.clone().unwrap_or_else(|| ctx.t("Admin.unavailable"))
            };
            let control = if server.available {
                view! {
                    <form class="grid gap-2" method="post" action=maintenance_action>
                        <input type="hidden" name="enabled" value="true" />
                        <input class="toph-field !min-h-11" name="message" placeholder=ctx.t("Admin.maintenanceMessage") required="required" />
                        <button class=format!("toph-button toph-button--danger w-full {compact_button}") type="submit">{ctx.t("Admin.startMaintenance")}</button>
                    </form>
                }
                .into_any()
            } else {
                view! {
                    <form method="post" action=maintenance_action>
                        <input type="hidden" name="enabled" value="false" />
                        <button class=format!("toph-button toph-button--secondary w-full {compact_button}") type="submit">{ctx.t("Admin.endMaintenance")}</button>
                    </form>
                }
                .into_any()
            };
            view! {
                <article class="border-t border-jade/20 pt-4">
                    <div class="mb-4">
                        <strong class="text-xl">{server.name.clone()}</strong>
                        <p class="text-sm text-mist">{status}</p>
                    </div>
                    {control}
                </article>
            }
        })
        .collect_view();

    // ----- audit -----
    let audit_block = match &data.audit {
        Some(entries) if !entries.is_empty() => entries
            .iter()
            .map(|entry| {
                let time = format_date(&entry.created_at, locale, false);
                let details = if entry.details.is_empty() {
                    None
                } else {
                    Some(view! {
                        <details class="mt-2 text-sm">
                            <summary class="cursor-pointer text-jade-light">{ctx.t("Admin.audit")}</summary>
                            <pre class="mt-1 whitespace-pre-wrap break-words text-xs text-mist">{entry.details.clone()}</pre>
                        </details>
                    })
                };
                view! {
                    <article class="border-t border-jade/20 py-3">
                        <strong class="block text-sm">{entry.action.clone()}</strong>
                        <span class="text-sm text-ancient-gold wrap-anywhere">{entry.target.clone()}</span>
                        <time class="block text-xs text-mist">{time}</time>
                        {details}
                    </article>
                }
            })
            .collect_view()
            .into_any(),
        _ => view! { <p class="text-sm text-mist">"—"</p> }.into_any(),
    };

    // ----- selected account characters -----
    let selected_panel = data.selected_account.map(|account_id| {
        let body = match &data.selected_characters {
            Some(characters) if !characters.is_empty() => characters
                .iter()
                .map(|character| {
                    let class = class_id_or_warrior(&character.archetype);
                    let class_name = crate::MESSAGES.t(locale, &format!("Classes.items.{class}.name"));
                    let level_label = ctx.tf("Admin.level", &[("level", &character.level.to_string())]);
                    let scheduled = character.deletion_scheduled_at.is_some();
                    let suffix = if scheduled { format!(" · {}", ctx.t("Admin.deletionScheduled")) } else { String::new() };
                    let restore_action = format!("/actions/admin/accounts/{account_id}/characters/{}/restore", character.id);
                    let delete_action = format!("/actions/admin/accounts/{account_id}/characters/{}", character.id);
                    let confirm = ctx.tf("Admin.scheduleDeletionQuestion", &[("name", &character.name)]);
                    let control = if scheduled {
                        view! {
                            <form method="post" action=restore_action>
                                <button class=format!("toph-button toph-button--secondary {compact_button}") type="submit">{ctx.t("Admin.cancelDeletion")}</button>
                            </form>
                        }
                        .into_any()
                    } else {
                        view! {
                            <form method="post" action=delete_action data-confirm=confirm>
                                <button class=format!("toph-button toph-button--danger {compact_button}") type="submit">{ctx.t("Admin.scheduleDeletion")}</button>
                            </form>
                        }
                        .into_any()
                    };
                    view! {
                        <article class="flex items-center justify-between gap-4 border-y border-jade/20 p-4 max-[560px]:flex-col max-[560px]:items-start">
                            <div>
                                <strong class="text-xl">{character.name.clone()}</strong>
                                <p class="text-sm text-mist">{format!("{class_name} · {level_label}{suffix}")}</p>
                            </div>
                            {control}
                        </article>
                    }
                })
                .collect_view()
                .into_any(),
            Some(_) => view! { <p class="text-sm text-mist">{ctx.t("Admin.characters")}: "—"</p> }.into_any(),
            None => view! { <p role="alert">{ctx.t("Admin.loadError")}</p> }.into_any(),
        };
        let close_href = format!("{admin_path}#contas");
        let kicker = format!("{} #{account_id}", ctx.t("Admin.account"));
        view! {
            <section class="jade-card mt-4" id="conta-personagens">
                <div class="mb-5 flex items-center justify-between gap-4 max-[560px]:items-start">
                    <div>
                        <p class="portal-kicker mb-3.5">{kicker}</p>
                        <h2 class="text-4xl">{ctx.t("Admin.characters")}</h2>
                    </div>
                    <a class=format!("toph-button toph-button--secondary {compact_button}") href=close_href>{ctx.t("Admin.close")}</a>
                </div>
                <div class="grid grid-cols-2 gap-3 max-[760px]:grid-cols-1">{body}</div>
            </section>
        }
    });

    let account = &data.account;
    view! {
        <div class="toph-page admin-page" data-scene="serena">
            {site_header(ctx)}
            <main class="mx-auto w-[min(1240px,calc(100%-32px))] pb-16 pt-44 max-[900px]:pt-24">
                <header class="grid justify-items-center gap-3 text-center">
                    <div>
                        <p class="portal-kicker mb-3.5">{ctx.t("Admin.kicker")}</p>
                        <h1 class="toph-page-heading mb-4">{ctx.t("Admin.title")}</h1>
                        <p class="max-w-2xl text-mist">{ctx.t("Admin.description")}</p>
                    </div>
                    <span class="text-sm tracking-[.08em] text-ancient-gold wrap-anywhere">
                        {account.user_name.clone()}
                        <small class="mt-1 block text-mist">{format!("#{}", account.account_id)}</small>
                    </span>
                </header>
                {message_block}
                <section class="my-8 grid grid-cols-4 gap-3 max-[800px]:grid-cols-2 max-[480px]:grid-cols-1" aria-label=ctx.t("Admin.operation")>
                    <article class=stat_class><span class="text-xs uppercase tracking-[.12em] text-ancient-gold">{ctx.t("Admin.accounts")}</span><strong class="text-4xl font-normal">{accounts_count}</strong></article>
                    <article class=stat_class><span class="text-xs uppercase tracking-[.12em] text-ancient-gold">{ctx.t("Admin.characters")}</span><strong class="text-4xl font-normal">{characters_count}</strong></article>
                    <article class=stat_class><span class="text-xs uppercase tracking-[.12em] text-ancient-gold">{ctx.t("Admin.realms")}</span><strong class="text-4xl font-normal">{realms_count}</strong></article>
                    <article class=stat_class><span class="text-xs uppercase tracking-[.12em] text-ancient-gold">{ctx.t("Admin.release")}</span><strong class="text-2xl font-normal">{release_text}</strong></article>
                </section>
                <details class="jade-card mb-7" id="balance-editor">
                    <summary class="cursor-pointer font-display text-2xl text-ancient-gold">{ctx.t("Balance.title")}</summary>
                    {balance_editor}
                </details>
                <section id="news-editor" class="jade-card mb-7" aria-labelledby="editor-title">
                    <div class="mb-6 flex flex-wrap items-center justify-between gap-3">
                        <h2 id="editor-title">{ctx.t("News.heading")}</h2>
                        <div class="flex flex-wrap gap-2" role="group" aria-label=ctx.t("News.language")>{locale_tabs}</div>
                    </div>
                    <div class="grid gap-8 lg:grid-cols-[1.4fr_1fr]">
                        <form method="post" action=form_action>
                            <input type="hidden" name="locale" value=data.news_locale.code() />
                            <fieldset class="grid min-w-0 gap-4">
                                <label class="grid min-w-0 gap-1 text-jade-light">{ctx.t("News.title")}
                                    <input class="toph-field" name="title" required="required" maxlength="140" value=title_val />
                                </label>
                                <div class="grid gap-4 sm:grid-cols-2">
                                    <label class="grid min-w-0 gap-1 text-jade-light">{ctx.t("News.category")}
                                        <input class="toph-field" name="category" required="required" maxlength="40" value=category_val />
                                    </label>
                                    <label class="grid min-w-0 gap-1 text-jade-light">{ctx.t("News.scene")}
                                        <select class="toph-field" name="scene">{scene_options}</select>
                                    </label>
                                </div>
                                <label class="grid min-w-0 gap-1 text-jade-light">{ctx.t("News.body")}
                                    <textarea class="toph-field" rows="6" name="body" required="required" maxlength="4000">{body_val}</textarea>
                                </label>
                                <div class="flex flex-wrap gap-2">
                                    <button class=button_class("primary", false) type="submit">{publish_label}</button>
                                    {cancel_edit}
                                </div>
                            </fieldset>
                        </form>
                        <div class="grid gap-4 content-start">{news_list}</div>
                    </div>
                </section>
                <div class="grid grid-cols-[minmax(0,1.55fr)_minmax(320px,.75fr)] items-start gap-4 max-[980px]:grid-cols-1">
                    <section class="jade-card" id="contas" aria-labelledby="accounts-title">
                        <div class="mb-6 flex items-end justify-between gap-5 max-[640px]:flex-col max-[640px]:items-stretch">
                            <div>
                                <p class="portal-kicker mb-3.5">{ctx.t("Admin.moderation")}</p>
                                <h2 id="accounts-title" class="text-4xl">{ctx.t("Admin.accounts")}</h2>
                            </div>
                            <form method="get" action=admin_path.clone() class="flex items-end gap-2">
                                <label class="grid gap-2 text-xs uppercase text-mist">{ctx.t("Admin.search")}
                                    <input class="toph-field !min-h-11 !w-48" name="q" value=data.account_query.clone() placeholder=ctx.t("Admin.accountName") />
                                </label>
                                <input type="hidden" name="pagina" value="1" />
                                <button class=format!("toph-button toph-button--secondary {compact_button}") type="submit">{ctx.t("Admin.search")}</button>
                            </form>
                        </div>
                        {accounts_block}
                    </section>
                    <aside class="grid gap-4">
                        <section class="jade-card" id="reinos">
                            <p class="portal-kicker mb-3.5">{ctx.t("Admin.operation")}</p>
                            <h2 class="mb-5 text-3xl">{ctx.t("Admin.maintenanceTitle")}</h2>
                            <form class="mb-5" method="post" action="/actions/admin/realms">
                                <fieldset class="grid gap-3">
                                    <label>{ctx.t("Admin.realmName")}
                                        <input class="toph-field" name="name" required="required" minlength="2" maxlength="40" />
                                    </label>
                                    <label>{ctx.t("Admin.region")}
                                        <input class="toph-field" name="region" required="required" pattern="[a-zA-Z0-9\\-]{2,12}" value="BR" />
                                    </label>
                                    <button class="toph-button toph-button--primary min-w-0!" type="submit">{ctx.t("Admin.createRealm")}</button>
                                </fieldset>
                            </form>
                            <div class="grid gap-3">{server_cards}</div>
                        </section>
                        <section class="jade-card">
                            <p class="portal-kicker mb-3.5">{ctx.t("Admin.security")}</p>
                            <h2 class="mb-5 text-3xl">{ctx.t("Admin.audit")}</h2>
                            <div class="grid max-h-[420px] gap-1 overflow-y-auto pr-1">{audit_block}</div>
                        </section>
                    </aside>
                </div>
                {selected_panel}
            </main>
            {site_footer(ctx)}
            {floating_navigation(ctx)}
        </div>
    }
    .into_any()
}

pub fn _balance_keys() -> &'static [&'static str] {
    &BALANCE_STAT_KEYS
}

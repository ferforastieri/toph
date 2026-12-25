use leptos::prelude::*;

use crate::api::{ApiError, ClientRelease, GameServer, format_bytes};
use crate::i18n::{CLASS_IDS, class_id_or_warrior, class_slug};
use crate::view::{
    MAX_LEVEL, ViewCtx, account_action_button, button_class, empty_view, next_prestige_tier,
    portal_intro, portal_page, prestige_badge, prestige_tier_for_level,
};

pub fn game_page(ctx: &ViewCtx) -> AnyView {
    let pillars = [
        (
            "I",
            ctx.t("Game.pillar1Title"),
            ctx.t("Game.pillar1Text"),
            false,
        ),
        (
            "II",
            ctx.t("Game.pillar2Title"),
            ctx.t("Game.pillar2Text"),
            true,
        ),
        (
            "III",
            ctx.t("Game.pillar3Title"),
            ctx.t("Game.pillar3Text"),
            false,
        ),
    ];
    let pillar_views = pillars
        .into_iter()
        .map(|(mark, title, text, has_id)| {
            let id = if has_id { "skills" } else { "" };
            view! {
                <article class="toph-glass-card" id=id>
                    <span class="font-display text-xl text-ancient-gold">{mark}</span>
                    <h3>{title}</h3>
                    <p>{text}</p>
                </article>
            }
        })
        .collect_view();
    let reconstruction = [
        (ctx.t("Game.accessTitle"), ctx.t("Game.accessText")),
        (ctx.t("Game.charactersTitle"), ctx.t("Game.charactersText")),
        (ctx.t("Game.worldTitle"), ctx.t("Game.worldText")),
    ];
    let reconstruction_views = reconstruction
        .into_iter()
        .map(|(title, text)| {
            view! {
                <article class="mt-5 border-l border-ancient-gold pl-5">
                    <h3 class="font-display text-xl text-ancient-gold">{title}</h3>
                    <p class="mt-1 text-lg">{text}</p>
                </article>
            }
        })
        .collect_view();
    let primary = format!("{} min-w-0!", button_class("primary", true));
    let secondary = format!("{} min-w-0!", button_class("secondary", true));
    let account_button = account_action_button(ctx, secondary, ctx.t("Game.createAccount"));
    let classes_href = ctx.path(&crate::i18n::Page::Characters);
    let body = view! {
        <div class="scroll-mt-8 text-center">
            {portal_intro(
                ctx,
                ctx.t("Game.kicker"),
                ctx.t("Game.title"),
                ctx.t("Game.description"),
                view! {
                    <div class="portal-actions">
                        <a class=primary href=classes_href.clone()>{ctx.t("Game.meetClasses")}</a>
                        {account_button}
                    </div>
                }.into_any(),
            )}
        </div>
        <section id="sobre" class="scroll-mt-8 text-center">
            <p class="portal-kicker">{ctx.t("Game.proposalKicker")}</p>
            <h2 class="portal-heading mx-auto mt-3 max-w-4xl">{ctx.t("Game.proposalTitle")}</h2>
            <div class="portal-cards">{pillar_views}</div>
        </section>
        <section class="grid items-center gap-10 lg:grid-cols-2">
            <img class="h-auto w-full border-y border-ancient-gold shadow-xl" src="/media/landing/solmar.webp" alt=ctx.t("Game.imageAlt") width="1920" height="1080" />
            <div class="bg-abyss/65 p-5 sm:p-8">
                <p class="portal-kicker">{ctx.t("Game.reconstructionKicker")}</p>
                <h2 class="portal-heading mt-3">{ctx.t("Game.reconstructionTitle")}</h2>
                {reconstruction_views}
            </div>
        </section>
        <section class="text-center">
            <p class="portal-kicker">{ctx.t("Game.firstStepKicker")}</p>
            <h2 class="portal-heading mt-3">{ctx.t("Game.firstStepTitle")}</h2>
            <p class="mx-auto mt-4 max-w-2xl text-balance text-xl">{ctx.t("Game.firstStepText")}</p>
            <a class=format!("{} mt-7", button_class("primary", false)) href=classes_href>{ctx.t("Game.chooseClass")}</a>
        </section>
    }.into_any();
    portal_page(ctx, "solmar", body)
}

pub fn characters_page(ctx: &ViewCtx, selected: &str) -> AnyView {
    let class_id = class_id_or_warrior(selected);
    let locale = ctx.locale;
    let name = crate::MESSAGES.t(locale, &format!("Classes.items.{class_id}.name"));
    let role = crate::MESSAGES.t(locale, &format!("Classes.items.{class_id}.role"));
    let epithet = crate::MESSAGES.t(locale, &format!("Classes.items.{class_id}.epithet"));
    let summary = crate::MESSAGES.t(locale, &format!("Classes.items.{class_id}.summary"));
    let class_range = crate::MESSAGES.t(locale, &format!("Classes.items.{class_id}.range"));
    let rhythm = crate::MESSAGES.t(locale, &format!("Classes.items.{class_id}.rhythm"));
    let specialty = crate::MESSAGES.t(locale, &format!("Classes.items.{class_id}.specialty"));
    let class_page = ctx.path(&crate::i18n::Page::Class(
        class_slug(locale, class_id).to_string(),
    ));
    let meet = ctx.t("Classes.meet");
    let choose = ctx.t("Classes.choose");
    let level_label = ctx.tf("Classes.level", &[("level", "110")]);
    let chooser = CLASS_IDS
        .iter()
        .map(|id| {
            let label = crate::MESSAGES.t(locale, &format!("Classes.items.{id}.name"));
            let href = format!("{}?classe={id}", ctx.path(&crate::i18n::Page::Characters));
            let pressed = if *id == class_id { "true" } else { "false" };
            let aria = ctx.tf("Classes.showEvolution", &[("name", &label)]);
            let crest = format!("/media/classes/{id}.svg");
            view! {
                <a class="toph-class-option grid place-items-center pb-5 text-center" href=href aria-pressed=pressed aria-label=aria>
                    <img class="w-full max-w-32" src=crest alt="" width="400" height="400" />
                    <span class="-mt-4 text-sm font-semibold uppercase tracking-[.055em] max-[600px]:-mt-1 max-[600px]:text-[clamp(.68rem,3.1vw,.84rem)] max-[600px]:normal-case max-[600px]:tracking-normal">{label}</span>
                </a>
            }
        })
        .collect_view();
    let primary = format!("{} min-w-0! px-4!", button_class("primary", false));
    let ghost = format!("{} min-w-0! px-4!", button_class("ghost", false));
    let choose_link = account_action_button(ctx, ghost, choose);
    let badge = prestige_badge(
        locale,
        class_id,
        110,
        true,
        "character-showcase__crest relative z-10 w-full max-w-[530px]",
    );
    let body = view! {
        <section aria-labelledby="character-showcase-title">
            <header class="mx-auto max-w-3xl pb-10 text-center">
                <p class="portal-kicker">{ctx.t("Classes.chooseAria")}</p>
                <h1 id="character-showcase-title" class="toph-page-heading mt-4">{ctx.t("Metadata.charactersPageTitle")}</h1>
                <p class="mx-auto mt-5 max-w-2xl text-xl text-balance leading-7">{ctx.t("Metadata.charactersPageDescription")}</p>
            </header>
            <div class="grid grid-cols-[minmax(0,.82fr)_minmax(380px,1.18fr)] items-center gap-10 max-[900px]:grid-cols-1">
                <div class="max-[900px]:order-2 max-[900px]:text-center">
                    <p class="text-xs uppercase tracking-[.2em] text-[#d6bd78]">{role.clone()}</p>
                    <h2 class="mt-3 font-display text-[clamp(2rem,4vw,4rem)] leading-tight text-[#fff3d0]">{name.clone()}</h2>
                    <p class="mt-4 font-toph text-xl text-[#e5cd8a]">{epithet}</p>
                    <p class="mt-6 max-w-xl text-lg leading-8 text-[#c7d5cc] max-[900px]:mx-auto">{summary}</p>
                    <dl class="mt-8 grid grid-cols-2 border-y border-[#a58a52]/70 text-left max-[520px]:grid-cols-1">
                        <div class="border-b border-r border-[#a58a52]/35 p-4">
                            <dt class="text-[.62rem] uppercase tracking-[.16em] text-[#9be2b5]">{ctx.t("Classes.range")}</dt>
                            <dd class="mt-1 text-lg text-[#f0ead8]">{class_range}</dd>
                        </div>
                        <div class="border-b border-r border-[#a58a52]/35 p-4">
                            <dt class="text-[.62rem] uppercase tracking-[.16em] text-[#9be2b5]">{ctx.t("Classes.rhythm")}</dt>
                            <dd class="mt-1 text-lg text-[#f0ead8]">{rhythm}</dd>
                        </div>
                        <div class="border-b border-r border-[#a58a52]/35 p-4">
                            <dt class="text-[.62rem] uppercase tracking-[.16em] text-[#9be2b5]">{ctx.t("Classes.specialty")}</dt>
                            <dd class="mt-1 text-lg text-[#f0ead8]">{specialty}</dd>
                        </div>
                        <div class="border-b border-r border-[#a58a52]/35 p-4">
                            <dt class="text-[.62rem] uppercase tracking-[.16em] text-[#9be2b5]">{level_label}</dt>
                            <dd class="mt-1 text-lg text-[#f0ead8]">"110 / 110"</dd>
                        </div>
                    </dl>
                    <div class="mt-8 grid max-w-xl grid-cols-2 gap-3 max-[900px]:mx-auto max-[520px]:grid-cols-1">
                        <a class=primary href=class_page>{meet}</a>
                        {choose_link}
                    </div>
                </div>
                <div class="character-showcase__stage relative grid min-h-[560px] place-items-center max-[900px]:min-h-[460px] max-[520px]:min-h-[360px]">
                    <span class="character-showcase__glow absolute size-[72%] rounded-full" aria-hidden="true"></span>
                    <span class="character-showcase__ring absolute size-[76%] rotate-45 border border-[#d9c478]/55" aria-hidden="true"></span>
                    <span class="character-showcase__ring character-showcase__ring--reverse absolute size-[90%] rounded-full border border-[#8bcba7]/35" aria-hidden="true"></span>
                    {badge}
                </div>
            </div>
            <div class="mt-10 grid grid-cols-9 gap-2 max-[1050px]:grid-cols-3 max-[520px]:gap-1" role="group" aria-label=ctx.t("Classes.chooseAria")>
                {chooser}
            </div>
        </section>
    }.into_any();
    portal_page(ctx, "aurora", body)
}

pub fn skills_page(ctx: &ViewCtx) -> AnyView {
    let locale = ctx.locale;
    let cards = CLASS_IDS
        .iter()
        .map(|id| {
            let name = crate::MESSAGES.t(locale, &format!("Classes.items.{id}.name"));
            let role = crate::MESSAGES.t(locale, &format!("Classes.items.{id}.role"));
            let class_range = crate::MESSAGES.t(locale, &format!("Classes.items.{id}.range"));
            let rhythm = crate::MESSAGES.t(locale, &format!("Classes.items.{id}.rhythm"));
            let specialty = crate::MESSAGES.t(locale, &format!("Classes.items.{id}.specialty"));
            let href = ctx.path(&crate::i18n::Page::Class(class_slug(locale, id).to_string()));
            view! {
                <a class="toph-glass-card group flex flex-col p-3 text-center" href=href>
                    {prestige_badge(locale, id, 30, true, "mx-auto w-full max-w-44")}
                    <h2 class="mt-3 font-display text-[clamp(1.2rem,1.7vw,1.65rem)] font-semibold text-[#f4efdc]">{name}</h2>
                    <p class="mt-2 text-xs uppercase tracking-[.14em] text-jade-light">{role}</p>
                    <dl class="mt-5 grid gap-2 border-t border-[#a58a52]/45 pt-4 text-left text-lg">
                        <div>
                            <dt class="text-sm uppercase tracking-wider text-jade-light">{ctx.t("Classes.range")}</dt>
                            <dd class="text-[#d4dfd7]">{class_range}</dd>
                        </div>
                        <div>
                            <dt class="text-sm uppercase tracking-wider text-jade-light">{ctx.t("Classes.rhythm")}</dt>
                            <dd class="text-[#d4dfd7]">{rhythm}</dd>
                        </div>
                        <div>
                            <dt class="text-sm uppercase tracking-wider text-jade-light">{ctx.t("Classes.specialty")}</dt>
                            <dd class="text-[#d4dfd7]">{specialty}</dd>
                        </div>
                    </dl>
                </a>
            }
        })
        .collect_view();
    let body = view! {
        {portal_intro(
            ctx,
            ctx.t("Navigation.skills"),
            ctx.t("Metadata.skillsPageTitle"),
            ctx.t("Metadata.skillsPageDescription"),
            empty_view(),
        )}
        <div class="mx-auto grid w-[min(1220px,100%)] grid-cols-4 gap-6 max-[1100px]:grid-cols-2 max-[560px]:grid-cols-1">
            {cards}
        </div>
    }.into_any();
    portal_page(ctx, "aurora", body)
}

pub fn class_page(ctx: &ViewCtx, class_id: &str, level: i64) -> AnyView {
    let locale = ctx.locale;
    let class_id = class_id_or_warrior(class_id);
    let level = level.clamp(0, MAX_LEVEL);
    let tier = prestige_tier_for_level(level);
    let next = next_prestige_tier(level);
    let name = crate::MESSAGES.t(locale, &format!("Classes.items.{class_id}.name"));
    let role = crate::MESSAGES.t(locale, &format!("Classes.items.{class_id}.role"));
    let epithet = crate::MESSAGES.t(locale, &format!("Classes.items.{class_id}.epithet"));
    let summary = crate::MESSAGES.t(locale, &format!("Classes.items.{class_id}.summary"));
    let calling = crate::MESSAGES.t(locale, &format!("Classes.items.{class_id}.calling"));
    let class_range = crate::MESSAGES.t(locale, &format!("Classes.items.{class_id}.range"));
    let rhythm = crate::MESSAGES.t(locale, &format!("Classes.items.{class_id}.rhythm"));
    let specialty = crate::MESSAGES.t(locale, &format!("Classes.items.{class_id}.specialty"));
    let index = CLASS_IDS.iter().position(|id| *id == class_id).unwrap_or(0);
    let prev_id = CLASS_IDS[(index + CLASS_IDS.len() - 1) % CLASS_IDS.len()];
    let next_id = CLASS_IDS[(index + 1) % CLASS_IDS.len()];
    let prev_name = crate::MESSAGES.t(locale, &format!("Classes.items.{prev_id}.name"));
    let next_name = crate::MESSAGES.t(locale, &format!("Classes.items.{next_id}.name"));
    let prev_href = ctx.path(&crate::i18n::Page::Class(
        class_slug(locale, prev_id).to_string(),
    ));
    let next_href = ctx.path(&crate::i18n::Page::Class(
        class_slug(locale, next_id).to_string(),
    ));
    let classes_href = ctx.path(&crate::i18n::Page::Characters);
    let primary = format!("{} min-w-0!", button_class("primary", true));
    let secondary = format!("{} min-w-0!", button_class("secondary", true));
    let choose = account_action_button(ctx, primary, ctx.t("Classes.choose"));
    let view_all_label = ctx.t("Classes.viewAll");
    let tier_name = crate::MESSAGES.t(locale, &format!("Prestige.tiers.{}.name", tier.id));
    let tier_stage = crate::MESSAGES.t(locale, &format!("Prestige.tiers.{}.stage", tier.id));
    let tier_description =
        crate::MESSAGES.t(locale, &format!("Prestige.tiers.{}.description", tier.id));
    let next_text = match next {
        Some(next_tier) => {
            let label = crate::MESSAGES.t(locale, &format!("Prestige.tiers.{}.name", next_tier.id));
            crate::MESSAGES.tf(
                locale,
                "Classes.nextCrest",
                &[("name", &label), ("level", &next_tier.level.to_string())],
            )
        }
        None => ctx.t("Classes.finalCrest"),
    };
    let badge = prestige_badge(locale, class_id, 110, true, "relative w-full max-w-[540px]");
    let evolution_badge = prestige_badge(locale, class_id, level, true, "w-full");
    let level_svg = crate::view::level_number(level, "block h-[clamp(3rem,6vw,5rem)]");
    let level_label = ctx.tf("Classes.level", &[("level", &level.to_string())]);
    let pct = (level as f32 / MAX_LEVEL as f32) * 100.0;
    let form_action = format!(
        "{}#evolucao",
        ctx.path(&crate::i18n::Page::Class(
            class_slug(locale, class_id).to_string()
        ))
    );
    let role_label = ctx.t("Classes.role");
    let range_label = ctx.t("Classes.range");
    let rhythm_label = ctx.t("Classes.rhythm");
    let specialty_label = ctx.t("Classes.specialty");
    let path_label = ctx.t("Classes.path");
    let body = view! {
        <div class="mx-auto grid w-[min(1180px,100%)] grid-cols-2 items-center gap-12 max-[850px]:grid-cols-1 max-[850px]:text-center">
            <div>
                <p class="portal-kicker">{format!("{path_label} · {role}")}</p>
                <h1 class="toph-page-heading my-5">{name.clone()}</h1>
                <p class="font-toph text-[clamp(1.3rem,2.5vw,2rem)] text-[#d6bc7d]">{epithet}</p>
                <p class="mt-7 max-w-xl text-lg leading-8 text-[#d7e3d8] max-[850px]:mx-auto">{summary}</p>
                <div class="portal-actions max-[850px]:mx-auto">
                    {choose}
                    <a class=secondary href=classes_href.clone()>{view_all_label}</a>
                </div>
            </div>
            <div class="relative grid min-h-[400px] place-items-center max-[700px]:min-h-[320px]">
                <div class="absolute size-[72%] rotate-45 border border-[#a9dcb9]/20 bg-[#0c4b3c]/16 shadow-[0_0_65px_rgba(40,185,111,.18)]" aria-hidden="true"></div>
                {badge}
            </div>
        </div>
        <div class="mx-auto grid w-[min(1100px,100%)] grid-cols-[.9fr_1.1fr] gap-16 max-[1000px]:grid-cols-1 max-[1000px]:gap-12">
            <div>
                <p class="portal-kicker">{ctx.t("Classes.identity")}</p>
                <h2 class="portal-heading mt-4">{ctx.t("Classes.following")}</h2>
                <p class="mt-7 text-lg leading-8 text-moonsteel">{calling}</p>
            </div>
            <dl class="toph-glass-card grid grid-cols-2 max-[520px]:grid-cols-1">
                <div class="border-b border-r border-jade/35 px-4 py-8">
                    <dt class="text-sm uppercase tracking-[.18em] text-[#d6bd78]">{role_label}</dt>
                    <dd class="mt-2 text-xl wrap-anywhere">{role.clone()}</dd>
                </div>
                <div class="border-b border-r border-jade/35 px-4 py-8">
                    <dt class="text-sm uppercase tracking-[.18em] text-[#d6bd78]">{range_label}</dt>
                    <dd class="mt-2 text-xl wrap-anywhere">{class_range}</dd>
                </div>
                <div class="border-b border-r border-jade/35 px-4 py-8">
                    <dt class="text-sm uppercase tracking-[.18em] text-[#d6bd78]">{rhythm_label}</dt>
                    <dd class="mt-2 text-xl wrap-anywhere">{rhythm}</dd>
                </div>
                <div class="border-b border-r border-jade/35 px-4 py-8">
                    <dt class="text-sm uppercase tracking-[.18em] text-[#d6bd78]">{specialty_label}</dt>
                    <dd class="mt-2 text-xl wrap-anywhere">{specialty}</dd>
                </div>
            </dl>
        </div>
        <section class="text-center" id="evolucao">
            <p class="portal-kicker">{ctx.t("Classes.crestRise")}</p>
            <h2 class="portal-heading mt-4">{ctx.t("Classes.achievements")}</h2>
            <div class="mx-auto mt-10 grid w-[min(1060px,100%)] grid-cols-[minmax(320px,.9fr)_minmax(320px,1.1fr)] items-center gap-10 text-left max-[780px]:grid-cols-1 max-[780px]:text-center">
                <div class="relative grid min-h-[480px] place-items-center max-[520px]:min-h-[350px]">
                    <span class="character-showcase__glow absolute size-[72%] rounded-full" aria-hidden="true"></span>
                    <span class="character-showcase__ring absolute size-[72%] rotate-45 border border-[#d9c478]/55" aria-hidden="true"></span>
                    <span class="character-showcase__ring character-showcase__ring--reverse absolute size-[88%] rounded-full border border-[#8bcba7]/35" aria-hidden="true"></span>
                    <div class="prestige-ritual__reveal relative z-10 grid w-full max-w-[460px] place-items-center">
                        <span class="prestige-ritual__beam absolute inset-y-[8%] left-1/2 w-[18%] -translate-x-1/2" aria-hidden="true"></span>
                        {evolution_badge}
                    </div>
                </div>
                <div class="max-[780px]:mx-auto max-[780px]:max-w-xl">
                    <p class="text-xs uppercase tracking-[.18em] text-jade-light">{tier_stage}</p>
                    <div class="mt-2 flex flex-wrap items-end gap-5 max-[780px]:justify-center">
                        {level_svg}
                        <div class="pb-1">
                            <span class="block text-[.62rem] uppercase tracking-[.18em] text-[#9be2b5]">{level_label}</span>
                            <h3 class="mt-1 font-display text-[clamp(1.4rem,2.8vw,2.5rem)] leading-tight text-[#fff3d0]">{tier_name}</h3>
                        </div>
                    </div>
                    <p class="mt-6 text-base leading-7 text-[#d4dfd7]">{tier_description}</p>
                    <p class="mt-5 text-sm text-[#e5cd8a]">{next_text}</p>
                    <form class="mt-8" method="get" action=form_action>
                        <label class="grid gap-3 text-[.65rem] uppercase tracking-[.15em] text-[#edf3eb]">
                            {ctx.t("Classes.chooseLevel")}
                            <input class="toph-range" type="range" name="nivel" min="0" max=MAX_LEVEL.to_string() value=level.to_string()
                                style=format!("--fill: {pct}%") data-auto-submit="true" />
                        </label>
                        <noscript><button class=button_class("secondary", false) type="submit">"OK"</button></noscript>
                    </form>
                    <div class="flex justify-between text-sm text-jade-light" aria-hidden="true"><span>"0"</span><span>"110"</span></div>
                </div>
            </div>
        </section>
        <nav class="grid grid-cols-2 border-y border-[#9c8755] bg-abyss/50 text-[#edf1e7]" aria-label=ctx.t("Classes.otherAria")>
            <a class="border-r border-[#9c8755] px-8 py-6 text-left focus-visible:bg-black/20 max-[600px]:px-2" href=prev_href>
                <span class="text-xs uppercase tracking-[.16em] text-[#d6bd78]">{format!("← {}", ctx.t("Classes.previous"))}</span>
                <strong class="mt-2 block font-display text-[clamp(.9rem,3.4vw,2.5rem)] wrap-anywhere">{prev_name}</strong>
            </a>
            <a class="px-8 py-6 text-right focus-visible:bg-black/20 max-[600px]:px-2" href=next_href>
                <span class="text-xs uppercase tracking-[.16em] text-[#d6bd78]">{format!("{} →", ctx.t("Classes.next"))}</span>
                <strong class="mt-2 block font-display text-[clamp(.9rem,3.4vw,2.5rem)] wrap-anywhere">{next_name}</strong>
            </a>
        </nav>
    }.into_any();
    portal_page(ctx, "aurora", body)
}

pub fn realms_page(ctx: &ViewCtx, servers: Result<Vec<GameServer>, ApiError>) -> AnyView {
    let locale = ctx.locale;
    let server_cards = match servers {
        Ok(servers) if !servers.is_empty() => servers
            .into_iter()
            .map(|server| {
                let status = ctx.t(if server.available { "Realms.available" } else { "Realms.maintenance" });
                let status_class = if server.available { "text-jade-light" } else { "text-[#ffcaab]" };
                let maintenance = if !server.available {
                    server.maintenance_message.clone()
                } else {
                    None
                };
                view! {
                    <article class="toph-glass-card flex flex-wrap items-center justify-between gap-4 p-4 text-left wrap-anywhere">
                        <div>
                            <p class="portal-kicker">{server.region.clone()}</p>
                            <h3 class="mt-1 font-display text-2xl text-[#fff3d0]">{server.name.clone()}</h3>
                            {maintenance.map(|message| view! { <p class="mt-2 text-lg">{message}</p> })}
                        </div>
                        <span class=format!("font-display font-semibold {status_class}")>{status}</span>
                    </article>
                }
            })
            .collect_view()
            .into_any(),
        _ => view! { <p class="text-lg" role="status">{ctx.t("Realms.empty")}</p> }.into_any(),
    };
    let realm_systems = ["clans", "wars", "territories"].into_iter().map(|item| {
        (
            ctx.t(&format!("Realms.{item}Title")),
            ctx.t(&format!("Realms.{item}Subtitle")),
            ctx.t(&format!("Realms.{item}Description")),
        )
    });
    let system_cards = realm_systems
        .map(|(title, subtitle, description)| {
            view! {
                <article class="toph-glass-card">
                    <p class="text-base text-jade-light">{subtitle}</p>
                    <h3>{title}</h3>
                    <p>{description}</p>
                </article>
            }
        })
        .collect_view();
    let community = ctx.path(&crate::i18n::Page::Community);
    let _ = locale;
    let body = view! {
        {portal_intro(
            ctx,
            ctx.t("Realms.kicker"),
            ctx.t("Realms.title"),
            ctx.t("Realms.description"),
            view! {
                <div class="portal-actions">
                    <a class=button_class("primary", true) href="#reinos-disponiveis">{ctx.t("Realms.view")}</a>
                </div>
            }.into_any(),
        )}
        <section class="scroll-mt-8 text-center" id="reinos-disponiveis">
            <p class="portal-kicker">{ctx.t("Realms.availableKicker")}</p>
            <h2 class="portal-heading mt-3">{ctx.t("Realms.availableTitle")}</h2>
            <div class="mx-auto mt-8 grid max-w-4xl gap-6">{server_cards}</div>
        </section>
        <section class="text-center">
            <p class="portal-kicker">{ctx.t("Realms.systemsKicker")}</p>
            <h2 class="portal-heading mt-3">{ctx.t("Realms.systemsTitle")}</h2>
            <p class="mx-auto mt-4 max-w-2xl text-balance text-xl">{ctx.t("Realms.systemsText")}</p>
            <div class="portal-cards">{system_cards}</div>
            <a class=format!("{} mt-10", button_class("primary", false)) href=community>{ctx.t("Realms.followCommunity")}</a>
        </section>
    }.into_any();
    portal_page(ctx, "corsaria", body)
}

pub fn download_page(ctx: &ViewCtx, release: Option<ClientRelease>) -> AnyView {
    let locale = ctx.locale;
    let primary = format!("{} min-w-0!", button_class("primary", true));
    let secondary = format!("{} min-w-0!", button_class("secondary", true));
    let account_button = account_action_button(ctx, secondary, ctx.t("Download.createAccount"));
    let release_link = release.map(|release| {
        let version = release.version.chars().take(8).collect::<String>();
        let date = crate::i18n::format_date(&release.published_at, locale, true);
        let label = ctx.tf(
            "Download.releaseDetails",
            &[("version", &version), ("size", &format_bytes(release.total_size)), ("date", &date)],
        );
        view! {
            <a class="text-lg text-ancient-gold underline" href=release.launcher_url>{format!("{label} ↓")}</a>
        }
    });
    let body = view! {
        {portal_intro(
            ctx,
            ctx.t("Download.kicker"),
            ctx.t("Download.title"),
            ctx.t("Download.description"),
            view! {
                <div class="portal-actions">
                    <a class=primary href="/game/TophLauncher.exe" download="download">{ctx.t("Download.downloadLauncher")}</a>
                    {account_button}
                </div>
                {release_link}
            }.into_any(),
        )}
    }.into_any();
    portal_page(ctx, "solmar", body)
}

pub fn community_page(ctx: &ViewCtx) -> AnyView {
    let primary = format!("{} min-w-0!", button_class("primary", true));
    let secondary = format!("{} min-w-0!", button_class("secondary", true));
    let account_button = account_action_button(ctx, primary, ctx.t("Community.createAccount"));
    let home = ctx.path(&crate::i18n::Page::Home);
    let cards = ["guides", "clans", "development"]
        .into_iter()
        .map(|item| {
            view! {
                <article class="toph-glass-card">
                    <h3>{ctx.t(&format!("Community.{item}Title"))}</h3>
                    <p>{ctx.t(&format!("Community.{item}Description"))}</p>
                </article>
            }
        })
        .collect_view();
    let body = view! {
        {portal_intro(
            ctx,
            ctx.t("Community.kicker"),
            ctx.t("Community.title"),
            ctx.t("Community.description"),
            view! {
                <div class="portal-actions">
                    {account_button}
                    <a class=secondary href=home>{ctx.t("Community.backHome")}</a>
                </div>
            }.into_any(),
        )}
        <section class="text-center">
            <p class="portal-kicker">{ctx.t("Community.doorsKicker")}</p>
            <h2 class="portal-heading mt-3">{ctx.t("Community.doorsTitle")}</h2>
            <div class="portal-cards">{cards}</div>
            <p class="mx-auto mt-9 max-w-2xl text-balance text-lg">{ctx.t("Community.notice")}</p>
        </section>
    }
    .into_any();
    portal_page(ctx, "serena", body)
}

pub fn commerce_page(ctx: &ViewCtx, shop: bool) -> AnyView {
    let prefix = if shop {
        "Commerce.shop"
    } else {
        "Commerce.trade"
    };
    let community = ctx.path(&crate::i18n::Page::Community);
    let body = view! {
        {portal_intro(
            ctx,
            ctx.t(&format!("{prefix}Eyebrow")),
            ctx.t(&format!("{prefix}Title")),
            ctx.t(&format!("{prefix}Description")),
            view! {
                <div class="portal-actions">
                    <a class=button_class("primary", true) href=community>{ctx.t("Commerce.follow")}</a>
                </div>
            }.into_any(),
        )}
    }.into_any();
    portal_page(ctx, "corsaria", body)
}

pub fn offline_page(ctx: &ViewCtx) -> AnyView {
    let home = ctx.path(&crate::i18n::Page::Home);
    let body = view! {
        {portal_intro(
            ctx,
            ctx.t("Offline.kicker"),
            ctx.t("Offline.title"),
            ctx.t("Offline.description"),
            view! {
                <div class="portal-actions">
                    <a class=button_class("primary", true) href=home>{ctx.t("Offline.retry")}</a>
                </div>
            }.into_any(),
        )}
    }
    .into_any();
    portal_page(ctx, "solmar", body)
}

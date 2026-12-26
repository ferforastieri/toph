use leptos::prelude::*;

use crate::api::{ApiError, NewsPage};
use crate::i18n::{CLASS_IDS, Locale, Page, class_id_or_warrior, class_slug};
use crate::view::{
    MAX_LEVEL, PRESTIGE_TIERS, ViewCtx, account_links, button_class, class_crest, empty_view,
    floating_navigation, level_number, next_prestige_tier, portal_intro, prestige_badge,
    prestige_tier_for_level, section_title_plaque, site_footer, site_header,
};

pub fn home_page(
    ctx: &ViewCtx,
    news: Result<NewsPage, ApiError>,
    news_page: u32,
    class_id: &str,
    level: i64,
) -> AnyView {
    let class_id = class_id_or_warrior(class_id);
    let level = level.clamp(0, MAX_LEVEL);
    let nav = ctx.t("Navigation.download");
    let hero_title = ctx.t("Home.title");
    let description = ctx.t("Home.description");
    let kicker = ctx.t("Home.kicker");
    let meet_classes = ctx.t("Home.meetClasses");
    let choose_path = ctx.t("Home.choosePath");
    let classes_title = ctx.t("Home.charactersTitle");
    let classes_description = ctx.t("Home.charactersDescription");
    let news_title = ctx.t("Home.newsTitle");
    let follow = ctx.t("Home.followCommunity");
    let news_link = ctx.path(&Page::Community);
    let hero_primary = format!("{} w-full min-w-0!", button_class("primary", true));
    let hero_secondary = format!("{} w-full min-w-0!", button_class("secondary", true));
    view! {
        <div class="toph-page portal-home" data-scene="serena">
            <section class="relative isolate grid min-h-[100svh] place-items-center overflow-hidden" id="inicio" aria-labelledby="hero-title">
                <div data-testid="hero-image" class="absolute inset-0 -z-30 animate-hero-arrival bg-[url('/media/landing/solmar.webp')] bg-cover bg-center max-[700px]:bg-[58%_center]" aria-hidden="true"></div>
                <div class="absolute inset-0 -z-20 bg-[radial-gradient(ellipse_at_50%_43%,#031f1a52,transparent_43%,#01251ddd_100%),linear-gradient(180deg,#00271d70,transparent_35%,#02261de6_100%)]" aria-hidden="true"></div>
                {site_header(ctx)}
                <div class="toph-intro relative flex w-[min(1000px,calc(100%-32px))] flex-col items-center text-center">
                    <p class="mb-3 font-display text-[clamp(.72rem,1.2vw,.9rem)] font-bold uppercase tracking-[.28em] text-[#cbffdb] [text-shadow:0_2px_4px_#031b16,0_0_8px_#031b16]">{kicker}</p>
                    <img class="toph-wordmark h-auto" src="/media/branding/toph.svg" alt="Toph" width="1200" height="480" />
                    <h1 id="hero-title" class="mt-(--intro-gap) text-balance font-display text-[clamp(1.95rem,min(5vw,8svh),4.25rem)] font-semibold leading-[1.1] tracking-[.015em] text-[#fff3d0] [text-shadow:0_2px_2px_#291808,0_4px_8px_#031b16,0_0_22px_#04271f]">{hero_title}</h1>
                    <p class="mt-(--intro-gap) max-w-[640px] text-balance text-[clamp(1.125rem,1.65vw,1.4rem)] font-medium leading-[1.45] text-[#f3f5eb] [text-shadow:0_1px_3px_#031b16,0_0_7px_#031b16,0_0_12px_#031b16]">{description}</p>
                    <div class="mt-[calc(var(--intro-gap)+8px)] grid w-[min(660px,100%)] grid-cols-2 gap-4 max-[640px]:max-w-[340px] max-[640px]:grid-cols-1 max-[640px]:gap-1">
                        <a class=hero_primary href="#classes">{meet_classes}</a>
                        <a class=hero_secondary href="/game/TophLauncher.exe" download="download">{nav}</a>
                    </div>
                    {account_links(ctx)}
                </div>
                <a class="absolute bottom-[clamp(8px,calc(10svh-64px),24px)] left-1/2 grid -translate-x-1/2 place-items-center gap-1 font-display text-[.65rem] uppercase tracking-[.16em] text-[#d7e6d7]" href="#classes">
                    {choose_path}<span class="text-xl text-[#72d99c]">"↓"</span>
                </a>
            </section>
            <main>
                <section class="toph-dark-section toph-scene-classes flex min-h-[100svh] flex-col px-6 max-[700px]:px-4" id="classes">
                    {section_title_plaque(classes_title, None, Some(classes_description))}
                    <div class="flex flex-1 items-center">
                        {prestige_evolution(ctx, class_id, level)}
                    </div>
                </section>
                <section class="mx-auto grid w-[min(1280px,100%)] grid-cols-1 gap-7 px-4 text-center text-moonsteel sm:px-8" id="noticias" aria-labelledby="news-title">
                    {section_title_plaque(news_title, Some("news-title"), None)}
                    {news_list(ctx, news, news_page)}
                    <a class=format!("{} justify-self-center", button_class("secondary", false)) href=news_link>{follow}</a>
                </section>
            </main>
            {site_footer(ctx)}
            {floating_navigation(ctx)}
        </div>
    }
    .into_any()
}

fn prestige_evolution(ctx: &ViewCtx, class_id: &'static str, level: i64) -> AnyView {
    let locale = ctx.locale;
    let tier = prestige_tier_for_level(level);
    let next = next_prestige_tier(level);
    let home = ctx.path(&Page::Home);

    let chooser = CLASS_IDS
        .iter()
        .map(|id| {
            let name = crate::MESSAGES.t(locale, &format!("Classes.items.{id}.name"));
            let selected = *id == class_id;
            let pressed = if selected { "true" } else { "false" };
            let href = format!("{home}?classe={id}&nivel={level}#classes");
            let aria = crate::MESSAGES.tf(locale, "Classes.showEvolution", &[("name", &name)]);
            let crest = format!("/media/classes/{id}.svg");
            view! {
                <a class="toph-class-option grid place-items-center pb-5 text-center" href=href aria-pressed=pressed aria-label=aria>
                    <img class="w-full max-w-32" src=crest alt="" width="400" height="400" />
                    <span class="-mt-4 text-sm font-semibold uppercase tracking-[.055em] max-[600px]:-mt-1 max-[600px]:text-[clamp(.68rem,3.1vw,.84rem)] max-[600px]:normal-case max-[600px]:tracking-normal">{name}</span>
                </a>
            }
        })
        .collect_view();

    let tier_name = crate::MESSAGES.t(locale, &format!("Prestige.tiers.{}.name", tier.id));
    let tier_stage = crate::MESSAGES.t(locale, &format!("Prestige.tiers.{}.stage", tier.id));
    let tier_description =
        crate::MESSAGES.t(locale, &format!("Prestige.tiers.{}.description", tier.id));
    let class_name = crate::MESSAGES.t(locale, &format!("Classes.items.{class_id}.name"));
    let class_role = crate::MESSAGES.t(locale, &format!("Classes.items.{class_id}.role"));
    let class_epithet = crate::MESSAGES.t(locale, &format!("Classes.items.{class_id}.epithet"));
    let class_slug_value = class_slug(locale, class_id).to_string();
    let meet_href = ctx.path(&Page::Class(class_slug_value));
    let meet_label = ctx.t("Classes.meet");
    let choose_level = ctx.t("Classes.chooseLevel");
    let next_text = match next {
        Some(next_tier) => {
            let next_name =
                crate::MESSAGES.t(locale, &format!("Prestige.tiers.{}.name", next_tier.id));
            crate::MESSAGES.tf(
                locale,
                "Classes.nextCrest",
                &[
                    ("name", &next_name),
                    ("level", &next_tier.level.to_string()),
                ],
            )
        }
        None => ctx.t("Classes.finalCrest"),
    };

    let steps = std::iter::once(("beginning", 0i64, ctx.t("Classes.beginning")))
        .chain(PRESTIGE_TIERS.iter().map(|item| {
            (
                item.id,
                item.level,
                crate::MESSAGES.t(locale, &format!("Prestige.tiers.{}.name", item.id)),
            )
        }))
        .collect::<Vec<_>>();
    let tier_links = steps
        .into_iter()
        .map(|(_id, step_level, label)| {
            let reached = level >= step_level;
            let filter = if reached { "opacity-100" } else { "opacity-65 grayscale-[.45]" };
            let href = format!("{home}?classe={class_id}&nivel={step_level}#classes");
            let aria = crate::MESSAGES.tf(
                locale,
                "Classes.showTier",
                &[("name", &label), ("level", &step_level.to_string())],
            );
            view! {
                <a class="relative z-10 grid cursor-pointer justify-items-center gap-2 border-0 bg-transparent font-medium text-[#eef2e9] [text-shadow:0_2px_4px_#010e0c,0_0_8px_#021713] focus-visible:text-white"
                    href=href aria-label=aria>
                    {prestige_badge(locale, class_id, step_level, true, &format!("w-16 transition-[filter,opacity] {filter}"))}
                    <strong class="text-xs font-normal">{label}</strong>
                </a>
            }
        })
        .collect_view();

    let pct = (level as f32 / MAX_LEVEL as f32) * 100.0;
    let meter_style = format!("--prestige-progress: {pct}%");
    let form_action = format!("{home}#classes");
    let badge = prestige_badge(locale, class_id, level, true, "w-full");
    let level_svg = level_number(
        level,
        "flex h-[clamp(3rem,6vw,5rem)] max-[900px]:justify-center",
    );
    let gate_style = format!(
        "box-shadow: 0 0 65px color-mix(in srgb, {}, transparent 55%)",
        tier.color
    );
    let range_style = format!("--fill: {pct}%");
    let ghost_button = format!("{} -mt-2", button_class("ghost", false));

    view! {
        <div class="mx-auto mt-0 w-[min(1240px,100%)]" data-testid="prestige-evolution">
            <div class="border-b border-[#d4b867] bg-transparent px-[clamp(1rem,2.4vw,2.5rem)] pb-9 pt-2 text-[#f7f4e8] [text-shadow:0_2px_4px_#010e0c,0_0_10px_#021713]">
                <div class=CLASS_CHOOSER_WRAPPER role="group" aria-label={ctx.t("Classes.chooseAria")}>
                    {chooser}
                </div>
                <div class="mt-10 grid grid-cols-[minmax(0,460px)_minmax(0,460px)] items-center justify-center gap-12 max-[900px]:grid-cols-1 max-[900px]:gap-7">
                    <div class="grid justify-items-center">
                        <div class="prestige-ritual relative mx-auto grid w-[min(460px,88vw)] place-items-center" data-tier=tier.id>
                            <div class="prestige-ritual__gate absolute size-[76%] rounded-full" style=gate_style aria-hidden="true"></div>
                            <div class="prestige-ritual__reveal relative z-10 grid w-full place-items-center">
                                <span class="prestige-ritual__beam absolute inset-y-[8%] left-1/2 w-[18%] -translate-x-1/2" aria-hidden="true"></span>
                                {badge}
                            </div>
                        </div>
                        <a class=ghost_button href=meet_href>{meet_label}</a>
                    </div>
                    <div class="w-full text-left max-[900px]:mx-auto max-[900px]:max-w-[460px] max-[900px]:text-center">
                        <p class="font-toph text-[.65rem] font-semibold uppercase tracking-[.18em] text-[#a8f2c4]">{class_role}</p>
                        <h3 class="mt-2 font-display text-[clamp(2rem,3.7vw,3.5rem)] font-medium leading-none text-[#f4efdc]">{class_name}</h3>
                        <p class="mt-3 font-medium leading-6 text-[#eef2e9]">{class_epithet}</p>
                        <div class="mt-5 max-[900px]:text-center">{level_svg}</div>
                        <p class="mt-6 text-xs uppercase tracking-[.18em] text-jade-light">{tier_stage}</p>
                        <h4 class="mt-1 text-[clamp(2rem,3.5vw,3.5rem)] leading-none text-[#f4efdc]">{tier_name}</h4>
                        <p class="mt-4 max-w-[460px] font-medium leading-6 text-[#f0f3ea] max-[900px]:mx-auto">{tier_description}</p>
                        <p class="mt-5 text-[#d7e5dc]">{next_text}</p>
                        <form class="mt-6 flex flex-wrap items-center gap-3 max-[720px]:justify-center max-[520px]:flex-col" method="get" action=form_action>
                            <input type="hidden" name="classe" value=class_id />
                            <label class="grid min-w-[240px] gap-2 text-[.65rem] font-semibold uppercase tracking-[.12em] text-[#edf3eb] max-[520px]:w-full">
                                {choose_level}
                                <input class="toph-range" type="range" name="nivel" min="0" max=MAX_LEVEL.to_string() value=level.to_string()
                                    style=range_style data-auto-submit="true" />
                            </label>
                            <noscript><button class=button_class("secondary", false) type="submit">"OK"</button></noscript>
                        </form>
                    </div>
                </div>
            </div>
            <div class="prestige-meter mt-7 overflow-x-auto pb-3" style=meter_style>
                <div class="relative grid min-w-[1180px] grid-cols-12 gap-2">
                    <span class="absolute left-[4.15%] right-[4.15%] top-[29px] h-[7px] overflow-hidden border-y border-[#dbc67f]/80 bg-[#071c18] shadow-[0_0_0_1px_#352d1c,0_0_12px_rgba(3,22,18,.85)]" aria-hidden="true">
                        <span class="block h-full bg-[linear-gradient(90deg,#b77a43,#d9bc65_28%,#5ec48a_72%,#d9dfd3)] shadow-[0_0_10px_rgba(102,218,148,.75)] transition-[width] duration-300" style=format!("width: {pct}%")></span>
                    </span>
                    {tier_links}
                </div>
            </div>
        </div>
    }
    .into_any()
}

const CLASS_CHOOSER_WRAPPER: &str =
    "grid grid-cols-9 gap-2 max-[1050px]:grid-cols-3 max-[520px]:gap-1";

pub fn news_list(ctx: &ViewCtx, news: Result<NewsPage, ApiError>, page: u32) -> AnyView {
    let locale = ctx.locale;
    let home = ctx.path(&Page::Home);
    let news = match news {
        Ok(news) => news,
        Err(_) => {
            let retry = format!("{home}?noticias={page}#noticias");
            return view! {
                <div role="alert">
                    <p class="mb-3">{ctx.t("News.error")}</p>
                    <a class=format!("{} min-h-11! min-w-0! px-7! py-2!", button_class("secondary", false)) href=retry>{ctx.t("News.retry")}</a>
                </div>
            }
            .into_any();
        }
    };
    if news.items.is_empty() {
        return view! {
            <p class="text-balance text-xl" role="status">{ctx.t("News.empty")}</p>
        }
        .into_any();
    }
    let articles = news
        .items
        .iter()
        .map(|item| {
            let scene = match item.article.scene.as_str() {
                "aurora" | "corsaria" | "serena" | "solmar" => item.article.scene.as_str(),
                _ => "solmar",
            };
            let image = format!("/media/landing/{scene}.webp");
            let date = crate::i18n::format_date(&item.published_at, locale, true);
            let body = item.article.body.clone();
            let read_label = ctx.t("News.read");
            let collapse_label = ctx.t("News.collapse");
            let long = body.chars().count() > 240;
            view! {
                <article class="news-article toph-glass-card">
                    <img class="aspect-[2.4] w-full object-cover" src=image width="1920" height="1080" alt="" />
                    <div class="p-3 sm:p-5">
                        <p class="text-sm font-medium text-jade-light">
                            {format!("{} · ", item.article.category)}
                            <time datetime=item.published_at.clone()>{date}</time>
                        </p>
                        <h3 class="mt-2 font-display text-xl leading-snug font-semibold text-[#fff3d0]">{item.article.title.clone()}</h3>
                        {if long {
                            view! {
                                <div class="mt-3 text-lg leading-relaxed whitespace-pre-wrap">
                                    <details class="group">
                                        <summary class="cursor-pointer list-none">
                                            <span class="line-clamp-3 group-open:hidden">{body.clone()}</span>
                                            <span class="mt-3 block text-base text-ancient-gold group-open:hidden">{format!("{read_label} ↓")}</span>
                                            <span class="hidden text-base text-ancient-gold group-open:block">{format!("{collapse_label} ↑")}</span>
                                        </summary>
                                        <p>{body}</p>
                                    </details>
                                </div>
                            }.into_any()
                        } else {
                            view! { <div class="mt-3 text-lg leading-relaxed whitespace-pre-wrap"><p>{body}</p></div> }.into_any()
                        }}
                    </div>
                </article>
            }
        })
        .collect_view();

    let pagination = if page > 1 || news.has_more {
        let prev_href = format!("{home}?noticias={}#noticias", page.saturating_sub(1).max(1));
        let next_href = format!("{home}?noticias={}#noticias", page + 1);
        let prev_disabled = page <= 1;
        let next_disabled = !news.has_more;
        let compact = format!(
            "{} min-h-11! min-w-0! px-7! py-2!",
            button_class("secondary", false)
        );
        view! {
            <div class="mt-5 flex flex-wrap items-center justify-center gap-3">
                {if prev_disabled {
                    view! { <span class=compact.clone() aria-disabled="true">{ctx.t("News.newer")}</span> }.into_any()
                } else {
                    view! { <a class=compact.clone() href=prev_href>{ctx.t("News.newer")}</a> }.into_any()
                }}
                <span aria-live="polite">{page}</span>
                {if next_disabled {
                    view! { <span class=compact.clone() aria-disabled="true">{ctx.t("News.older")}</span> }.into_any()
                } else {
                    view! { <a class=compact href=next_href>{ctx.t("News.older")}</a> }.into_any()
                }}
            </div>
        }
        .into_any()
    } else {
        empty_view()
    };

    view! {
        <div class="min-w-0 text-center">
            <div class="news-grid">{articles}</div>
            {pagination}
        </div>
    }
    .into_any()
}

// Small shared helper for pages that only need the default intro.
pub fn simple_intro(
    ctx: &ViewCtx,
    kicker_key: &str,
    title_key: &str,
    description_key: &str,
) -> AnyView {
    portal_intro(
        ctx,
        ctx.t(kicker_key),
        ctx.t(title_key),
        ctx.t(description_key),
        empty_view(),
    )
}

pub fn class_crest_icon(class_id: &str, selected: bool) -> AnyView {
    class_crest(class_id, "bronze", selected, "size-16", None)
}

pub fn _unused_locale() -> Locale {
    Locale::Pt
}

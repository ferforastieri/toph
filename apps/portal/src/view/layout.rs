use super::*;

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

pub(super) fn nav_dropdown(
    ctx: &ViewCtx,
    label: String,
    items: Vec<(&'static str, String)>,
) -> AnyView {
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

pub(super) fn social_icon(network: &str) -> AnyView {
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

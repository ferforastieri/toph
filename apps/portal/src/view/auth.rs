use leptos::prelude::*;

use crate::i18n::Page;
use crate::view::{
    ViewCtx, alert, button_class, empty_view, floating_navigation, site_footer, site_header,
};

#[allow(clippy::too_many_arguments)]
pub fn auth_page(
    ctx: &ViewCtx,
    registering: bool,
    error: Option<&str>,
    retry_after: Option<u64>,
    user_name: &str,
    turnstile_site_key: Option<&str>,
    is_production: bool,
    return_to: Option<&str>,
) -> AnyView {
    let login_href = ctx.path(&Page::Login);
    let register_href = ctx.path(&Page::Register);
    let home_href = ctx.path(&Page::Home);
    let login_active = if !registering { "true" } else { "false" };
    let register_active = if registering { "true" } else { "false" };
    let tab_class = "toph-choice grid min-h-12 place-items-center px-3 font-display text-sm font-semibold uppercase tracking-[.055em]";
    let label_class =
        "grid gap-2 text-[.82rem] font-semibold uppercase tracking-[.1em] text-jade-light";
    let title_key = if registering {
        "Auth.registerTitle"
    } else {
        "Auth.loginTitle"
    };
    let description_key = if registering {
        "Auth.registerDescription"
    } else {
        "Auth.loginDescription"
    };
    let submit_key = if registering {
        "Auth.registerSubmit"
    } else {
        "Auth.loginSubmit"
    };
    let action = if registering {
        "/actions/register"
    } else {
        "/actions/login"
    };

    let error_block = error.filter(|code| !code.is_empty()).map(|code| {
        let key = format!("Auth.errors.{code}");
        let mut message = if crate::MESSAGES.has(ctx.locale, &key) {
            ctx.t(&key)
        } else {
            ctx.t("Auth.errors.fallback")
        };
        if code == "rate_limited"
            && let Some(seconds) = retry_after
        {
            let minutes = seconds.div_ceil(60).max(1);
            let suffix = ctx.tp("Auth.retryAfter", "minutes", minutes as i64, &[]);
            message.push(' ');
            message.push_str(&suffix);
        }
        alert("error", message, "alert")
    });

    let confirm_field = if registering {
        view! {
            <label class=label_class>
                <span>{ctx.t("Auth.confirmPassword")}</span>
                <input class="toph-field" name="passwordConfirmation" type="password" autocomplete="new-password"
                    minlength="10" maxlength="200" required="required" />
            </label>
        }.into_any()
    } else {
        empty_view()
    };

    let turnstile_block = if registering {
        match turnstile_site_key {
            Some(site_key) => {
                let language = match ctx.locale {
                    crate::i18n::Locale::Pt => "pt-br",
                    crate::i18n::Locale::En => "en",
                    crate::i18n::Locale::Es => "es",
                };
                view! {
                    <div class="min-h-[65px] text-center" role="group" aria-label=ctx.t("Turnstile.aria")
                        data-turnstile="true" data-sitekey=site_key.to_string() data-language=language.to_string()
                        data-loading=ctx.t("Turnstile.loading") data-unavailable=ctx.t("Turnstile.unavailable")
                        data-failed=ctx.t("Turnstile.failed") data-expired=ctx.t("Turnstile.expired")
                        data-retry=ctx.t("Turnstile.retry") data-reload=ctx.t("Turnstile.reload")>
                        <p class="text-sm text-mist" data-turnstile-status="true" role="status">{ctx.t("Turnstile.loading")}</p>
                        <div data-turnstile-target="true" class="flex w-full justify-center"></div>
                    </div>
                    <input type="hidden" name="turnstileToken" value="" data-turnstile-input="true" />
                }.into_any()
            }
            None if !is_production => view! {
                <input type="hidden" name="turnstileToken" value="development-bypass" />
                <div class="flex min-h-[65px] w-full items-center justify-center" aria-label=ctx.t("Turnstile.aria")>
                    <p class="text-xs uppercase tracking-[.08em] text-mist">{ctx.t("Turnstile.development")}</p>
                </div>
            }.into_any(),
            None => view! {
                <input type="hidden" name="turnstileToken" value="" />
                <div class="flex min-h-[65px] w-full items-center justify-center" aria-label=ctx.t("Turnstile.aria")>
                    <p role="alert" class="text-sm text-danger">{ctx.t("Turnstile.notConfigured")}</p>
                </div>
            }.into_any(),
        }
    } else {
        empty_view()
    };

    let submit_class = format!("{} mt-1 w-full", button_class("primary", false));
    let submit_disabled = registering && turnstile_site_key.is_some();
    let return_input = return_to.map(|value| {
        view! { <input type="hidden" name="retorno" value=value.to_string() /> }
    });
    let submit_label = ctx.t(submit_key);
    let user_value = user_name.to_string();
    let password_autocomplete = if registering {
        "new-password"
    } else {
        "current-password"
    };
    let scene = if registering { "serena" } else { "solmar" };

    view! {
        <div class="toph-page" data-scene=scene>
            {site_header(ctx)}
            <main class="relative grid place-items-center px-6 pb-14 pt-44 max-[900px]:pt-24 max-[620px]:px-3">
                <section class="auth-panel relative w-[min(570px,100%)] px-[clamp(32px,6vw,56px)] py-8 max-[620px]:px-2 max-[620px]:py-4" aria-labelledby="auth-title">
                    <p class="portal-kicker mb-3.5 text-center">{ctx.t("Auth.playerPortal")}</p>
                    <h1 id="auth-title" class="toph-page-heading mb-3 text-center text-[clamp(1.8rem,4vw,3rem)]">{ctx.t(title_key)}</h1>
                    <p class="text-center text-lg text-balance leading-relaxed text-mist">{ctx.t(description_key)}</p>
                    <div class="my-6 grid grid-cols-2 gap-2 max-[416px]:grid-cols-1" role="tablist" aria-label=ctx.t("Auth.accessAria")>
                        <a class=tab_class role="tab" aria-selected=login_active href=login_href>{ctx.t("Auth.login")}</a>
                        <a class=tab_class role="tab" aria-selected=register_active href=register_href>{ctx.t("Auth.register")}</a>
                    </div>
                    {error_block}
                    <form class="grid grid-cols-1 gap-4" method="post" action=action>
                        {return_input}
                        <label class=label_class>
                            <span>{ctx.t("Auth.account")}</span>
                            <input class="toph-field" name="userName" autocomplete="username" minlength="3" maxlength="32" required="required"
                                value=user_value />
                        </label>
                        <label class=label_class>
                            <span>{ctx.t("Auth.password")}</span>
                            <input class="toph-field" name="password" type="password" autocomplete=password_autocomplete
                                minlength="10" maxlength="200" required="required" />
                        </label>
                        {confirm_field}
                        {turnstile_block}
                        <button class=submit_class type="submit" disabled=submit_disabled data-turnstile-submit="true">{submit_label}</button>
                    </form>
                    <a class="relative mt-6 block text-center text-xs text-mist" href=home_href>{format!("← {}", ctx.t("Auth.back"))}</a>
                </section>
            </main>
            {site_footer(ctx)}
            {floating_navigation(ctx)}
        </div>
    }
    .into_any()
}

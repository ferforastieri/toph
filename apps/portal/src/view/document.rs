use super::*;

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

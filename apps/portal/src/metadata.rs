use super::*;

pub(super) async fn manifest() -> Response {
    let value = json!({
        "id": "/",
        "name": "Toph - Portal oficial",
        "short_name": "Toph",
        "description": "Portal oficial de Toph, um MMORPG de fantasia. Conheça as classes e os reinos, crie sua conta e acompanhe o desenvolvimento.",
        "start_url": "/",
        "scope": "/",
        "display": "standalone",
        "background_color": "#041d19",
        "theme_color": "#041d19",
        "orientation": "any",
        "lang": "pt-BR",
        "categories": ["games", "entertainment"],
        "icons": [
            { "src": "/media/branding/seal.svg", "sizes": "any", "type": "image/svg+xml", "purpose": "any" },
            { "src": "/icons/app-192.png", "sizes": "192x192", "type": "image/png", "purpose": "any" },
            { "src": "/icons/app-512.png", "sizes": "512x512", "type": "image/png", "purpose": "any" },
            { "src": "/icons/safe-512.png", "sizes": "512x512", "type": "image/png", "purpose": "maskable" }
        ],
        "shortcuts": [
            { "name": "Minha conta", "short_name": "Conta", "url": "/pt/conta", "icons": [{ "src": "/icons/app-192.png", "sizes": "192x192" }] },
            { "name": "Reinos", "short_name": "Reinos", "url": "/pt/reinos", "icons": [{ "src": "/icons/app-192.png", "sizes": "192x192" }] },
            { "name": "Administração", "short_name": "Admin", "url": "/pt/administracao", "icons": [{ "src": "/icons/app-192.png", "sizes": "192x192" }] }
        ]
    });
    let mut response = Json(value).into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/manifest+json"),
    );
    response
}

pub(super) async fn robots(State(state): State<AppState>) -> Response {
    let host = state.site_url.clone();
    let body = format!(
        "User-agent: *\nAllow: /\nDisallow: /api/\n\nSitemap: {host}/sitemap.xml\nHost: {host}\n"
    );
    text_response(body, "text/plain; charset=utf-8")
}

pub(super) async fn sitemap(State(state): State<AppState>) -> Response {
    let mut urls = Vec::new();
    for locale in Locale::ALL {
        for page in [
            Page::Home,
            Page::Game,
            Page::Characters,
            Page::Skills,
            Page::Realms,
            Page::Download,
        ] {
            urls.push(format!(
                "{}{}",
                state.site_url,
                localized_path(locale, &page)
            ));
        }
        for id in CLASS_IDS {
            let page = Page::Class(crate::i18n::class_slug(locale, id).to_string());
            urls.push(format!(
                "{}{}",
                state.site_url,
                localized_path(locale, &page)
            ));
        }
    }
    let mut body = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for url in urls {
        body.push_str(&format!("  <url><loc>{url}</loc></url>\n"));
    }
    body.push_str("</urlset>\n");
    text_response(body, "application/xml; charset=utf-8")
}

pub(super) fn text_response(body: String, content_type: &'static str) -> Response {
    let mut response = body.into_response();
    response
        .headers_mut()
        .insert(header::CONTENT_TYPE, HeaderValue::from_static(content_type));
    response
}

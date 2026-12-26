mod components;
pub use components::*;
mod prestige;
pub use prestige::*;
mod layout;
pub use layout::*;
mod document;
pub use document::*;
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

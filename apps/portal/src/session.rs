use crate::api::AccountPermissions;
use std::collections::HashMap;

use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use chrono::{DateTime, Utc};

use crate::api::{Account, Session};
use crate::state::AppState;

pub const ACCESS_COOKIE: &str = "toph_access";
pub const REFRESH_COOKIE: &str = "toph_refresh";
pub const LOCALE_COOKIE: &str = "TOPH_LOCALE";

#[derive(Clone, Default)]
pub struct SessionCtx {
    pub account: Option<Account>,
    pub access_token: Option<String>,
    pub access_expires: Option<String>,
    pub refresh_token: Option<String>,
    pub refresh_expires: Option<String>,
    pub set_cookies: Vec<String>,
    pub backend_unavailable: bool,
}

impl SessionCtx {
    pub fn is_admin(&self) -> bool {
        self.account.as_ref().is_some_and(Account::is_admin)
    }

    pub fn access(&self) -> Option<&str> {
        self.access_token.as_deref()
    }

    pub fn from_session(state: &AppState, session: Session) -> Self {
        let mut ctx = Self::default();
        ctx.store_session(state, session);
        ctx
    }

    fn store_session(&mut self, state: &AppState, session: Session) {
        self.account = Some(session.account);
        self.access_token = Some(session.access_token.clone());
        self.access_expires = Some(session.expires_at.clone());
        self.refresh_token = Some(session.refresh_token.clone());
        self.refresh_expires = Some(session.refresh_expires_at.clone());
        self.set_cookies = vec![
            cookie_header(
                ACCESS_COOKIE,
                &session.access_token,
                Some(&session.expires_at),
                state.secure_cookies,
            ),
            cookie_header(
                REFRESH_COOKIE,
                &session.refresh_token,
                Some(&session.refresh_expires_at),
                state.secure_cookies,
            ),
        ];
    }

    pub fn clear(&mut self, state: &AppState) {
        self.account = None;
        self.access_token = None;
        self.access_expires = None;
        self.refresh_token = None;
        self.refresh_expires = None;
        self.set_cookies = vec![
            clear_cookie(ACCESS_COOKIE, state.secure_cookies),
            clear_cookie(REFRESH_COOKIE, state.secure_cookies),
        ];
    }

    pub async fn refresh(&mut self, state: &AppState) -> bool {
        let Some(refresh_token) = self.refresh_token.clone() else {
            return false;
        };
        match state.backend.refresh(&refresh_token).await {
            Ok(session) => {
                self.store_session(state, session);
                true
            }
            Err(error) => {
                if error.status == 503 {
                    self.backend_unavailable = true;
                } else {
                    self.clear(state);
                }
                false
            }
        }
    }
}

pub fn parse_cookies(headers: &HeaderMap) -> HashMap<String, String> {
    let mut cookies = HashMap::new();
    for value in headers.get_all(header::COOKIE) {
        let Ok(text) = value.to_str() else { continue };
        for pair in text.split(';') {
            let Some((name, value)) = pair.trim().split_once('=') else {
                continue;
            };
            cookies.insert(name.trim().to_string(), value.trim().to_string());
        }
    }
    cookies
}

pub fn cookie_value(headers: &HeaderMap, name: &str) -> Option<String> {
    parse_cookies(headers).get(name).cloned()
}

pub async fn load_session(state: &AppState, headers: &HeaderMap) -> SessionCtx {
    let cookies = parse_cookies(headers);
    let access = cookies
        .get(ACCESS_COOKIE)
        .cloned()
        .filter(|value| !value.is_empty());
    let refresh = cookies
        .get(REFRESH_COOKIE)
        .cloned()
        .filter(|value| !value.is_empty());
    let mut ctx = SessionCtx {
        access_token: access.clone(),
        refresh_token: refresh.clone(),
        ..Default::default()
    };

    if let Some(access_token) = access {
        match state.backend.me(&access_token).await {
            Ok(account) => {
                ctx.account = Some(account);
                return ctx;
            }
            Err(error) if error.status == 503 => {
                ctx.backend_unavailable = true;
                return ctx;
            }
            Err(_) => { /* expired or invalid access token: try refresh */ }
        }
    }

    if ctx.refresh_token.is_some() {
        if ctx.refresh(state).await {
            return ctx;
        }
    } else if ctx.access_token.is_some() {
        ctx.clear(state);
    }
    ctx
}

pub fn cookie_header(name: &str, value: &str, expires_iso: Option<&str>, secure: bool) -> String {
    let mut cookie = format!("{name}={value}; Path=/; HttpOnly; SameSite=Lax");
    if let Some(expires) = expires_iso.and_then(format_cookie_expiry) {
        cookie.push_str("; Expires=");
        cookie.push_str(&expires);
    } else {
        cookie.push_str("; Max-Age=2592000");
    }
    if secure {
        cookie.push_str("; Secure");
    }
    cookie
}

pub fn clear_cookie(name: &str, secure: bool) -> String {
    let mut cookie = format!(
        "{name}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0; Expires=Thu, 01 Jan 1970 00:00:00 GMT"
    );
    if secure {
        cookie.push_str("; Secure");
    }
    cookie
}

pub fn locale_cookie(locale: &str, secure: bool) -> String {
    let mut cookie = format!("{LOCALE_COOKIE}={locale}; Path=/; Max-Age=31536000; SameSite=Lax");
    if secure {
        cookie.push_str("; Secure");
    }
    cookie
}

fn format_cookie_expiry(iso: &str) -> Option<String> {
    let date = DateTime::parse_from_rfc3339(iso).ok()?.with_timezone(&Utc);
    Some(date.format("%a, %d %b %Y %H:%M:%S GMT").to_string())
}

pub fn append_cookies(mut response: Response, cookies: &[String]) -> Response {
    for cookie in cookies {
        if let Ok(value) = HeaderValue::from_str(cookie) {
            response.headers_mut().append(header::SET_COOKIE, value);
        }
    }
    response
}

pub fn redirect(
    location: &str,
    ctx: &SessionCtx,
    state: &AppState,
    locale: Option<&str>,
) -> Response {
    let mut cookies = ctx.set_cookies.clone();
    if let Some(locale) = locale {
        cookies.push(locale_cookie(locale, state.secure_cookies));
    }
    let mut response = (StatusCode::SEE_OTHER, [(header::LOCATION, location)]).into_response();
    response = append_cookies(response, &cookies);
    response
}

pub fn simple_redirect(location: &str) -> Response {
    (StatusCode::SEE_OTHER, [(header::LOCATION, location)]).into_response()
}

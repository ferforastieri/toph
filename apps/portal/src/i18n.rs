use std::collections::HashMap;

use chrono::DateTime;
use serde_json::Value;

pub const CLASS_IDS: [&str; 9] = [
    "warrior", "guardian", "thief", "priest", "wizard", "archer", "idoll", "magician", "soldier",
];

pub fn class_id_or_warrior(id: &str) -> &'static str {
    CLASS_IDS
        .iter()
        .copied()
        .find(|known| *known == id)
        .unwrap_or("warrior")
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Locale {
    Pt,
    En,
    Es,
}

impl Locale {
    pub const ALL: [Locale; 3] = [Locale::Pt, Locale::En, Locale::Es];

    pub fn code(self) -> &'static str {
        match self {
            Locale::Pt => "pt",
            Locale::En => "en",
            Locale::Es => "es",
        }
    }

    pub fn html_lang(self) -> &'static str {
        match self {
            Locale::Pt => "pt-BR",
            Locale::En => "en-US",
            Locale::Es => "es-ES",
        }
    }

    pub fn country_code(self) -> &'static str {
        match self {
            Locale::Pt => "BR",
            Locale::En => "US",
            Locale::Es => "ES",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "pt" => Some(Locale::Pt),
            "en" => Some(Locale::En),
            "es" => Some(Locale::Es),
            _ => None,
        }
    }

    pub fn from_accept_language(header: &str) -> Self {
        for part in header.split(',') {
            let tag = part.split(';').next().unwrap_or("").trim().to_lowercase();
            if tag.starts_with("es") {
                return Locale::Es;
            }
            if tag.starts_with("en") {
                return Locale::En;
            }
            if tag.starts_with("pt") {
                return Locale::Pt;
            }
        }
        Locale::Pt
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Page {
    Home,
    Game,
    Characters,
    Skills,
    Realms,
    Download,
    Community,
    Trade,
    Shop,
    Login,
    Register,
    Account,
    Play,
    Admin,
    Offline,
    Class(String),
}

pub fn localized_path(locale: Locale, page: &Page) -> String {
    let code = locale.code();
    let inner = match page {
        Page::Home => String::new(),
        Page::Game => match locale {
            Locale::Pt => "o-jogo".into(),
            Locale::En => "the-game".into(),
            Locale::Es => "el-juego".into(),
        },
        Page::Characters => match locale {
            Locale::Pt => "personagens".into(),
            Locale::En => "characters".into(),
            Locale::Es => "personajes".into(),
        },
        Page::Skills => "skills".into(),
        Page::Realms => match locale {
            Locale::Pt => "reinos".into(),
            Locale::En => "realms".into(),
            Locale::Es => "reinos".into(),
        },
        Page::Download => "download".into(),
        Page::Community => match locale {
            Locale::Pt => "comunidade".into(),
            Locale::En => "community".into(),
            Locale::Es => "comunidad".into(),
        },
        Page::Trade => match locale {
            Locale::Pt => "trocas".into(),
            Locale::En => "trade".into(),
            Locale::Es => "intercambios".into(),
        },
        Page::Shop => match locale {
            Locale::Pt => "loja".into(),
            Locale::En => "shop".into(),
            Locale::Es => "tienda".into(),
        },
        Page::Login => match locale {
            Locale::Pt => "entrar".into(),
            Locale::En => "sign-in".into(),
            Locale::Es => "iniciar-sesion".into(),
        },
        Page::Register => match locale {
            Locale::Pt => "criar-conta".into(),
            Locale::En => "create-account".into(),
            Locale::Es => "crear-cuenta".into(),
        },
        Page::Account => match locale {
            Locale::Pt => "conta".into(),
            Locale::En => "account".into(),
            Locale::Es => "cuenta".into(),
        },
        Page::Play => match locale {
            Locale::Pt => "jogar".into(),
            Locale::En => "play".into(),
            Locale::Es => "jugar".into(),
        },
        Page::Admin => match locale {
            Locale::Pt => "administracao".into(),
            Locale::En => "admin".into(),
            Locale::Es => "administracion".into(),
        },
        Page::Offline => match locale {
            Locale::Pt => "sem-conexao".into(),
            Locale::En => "offline".into(),
            Locale::Es => "sin-conexion".into(),
        },
        Page::Class(slug) => {
            let prefix = if matches!(locale, Locale::Es) {
                "clases"
            } else {
                "classes"
            };
            format!("{prefix}/{}", urlencoding::encode(slug))
        }
    };
    if inner.is_empty() {
        format!("/{code}")
    } else {
        format!("/{code}/{inner}")
    }
}

/// Parses the path after `/{locale}/`. Unknown paths return `None` (404).
pub fn parse_page(locale: Locale, rest: &str) -> Option<Page> {
    let rest = rest.trim_matches('/');
    if rest.is_empty() {
        return Some(Page::Home);
    }
    let first = rest.split('/').next().unwrap_or("");
    let page = match first {
        // game
        "o-jogo" | "the-game" | "el-juego" => Page::Game,
        // characters / classes
        "personagens" | "characters" | "personajes" => Page::Characters,
        "skills" => Page::Skills,
        "classes" | "clases" => {
            let slug = rest.strip_prefix(first)?.trim_matches('/');
            if slug.is_empty() || slug.contains('/') {
                return None;
            }
            let id = class_id_for_slug(locale, slug)?;
            Page::Class(class_slug(locale, id).to_string())
        }
        // realms
        "reinos" | "realms" => Page::Realms,
        // download
        "download" => Page::Download,
        // community
        "comunidade" | "community" | "comunidad" => Page::Community,
        // trade
        "trocas" | "trade" | "intercambios" => Page::Trade,
        // shop
        "loja" | "shop" | "tienda" => Page::Shop,
        // auth
        "entrar" | "sign-in" | "iniciar-sesion" => Page::Login,
        "criar-conta" | "create-account" | "crear-cuenta" => Page::Register,
        // account
        "conta" | "account" | "cuenta" | "cliente" => Page::Account,
        // play
        "jogar" | "play" | "jugar" => Page::Play,
        // admin
        "administracao" | "admin" | "administracion" | "painel" => Page::Admin,
        // offline
        "sem-conexao" | "offline" | "sin-conexion" => Page::Offline,
        _ => return None,
    };
    if rest != first && !matches!(page, Page::Class(_)) {
        return None;
    }
    Some(page)
}

pub fn class_slug(locale: Locale, id: &str) -> &'static str {
    match locale {
        Locale::Pt => match id {
            "warrior" => "guerreiro",
            "guardian" => "guardiao",
            "thief" => "ladino",
            "priest" => "sacerdote",
            "wizard" => "mago",
            "archer" => "arqueiro",
            "idoll" => "idol",
            "magician" => "magician",
            "soldier" => "soldado",
            _ => "",
        },
        Locale::En => match id {
            "warrior" => "warrior",
            "guardian" => "guardian",
            "thief" => "thief",
            "priest" => "priest",
            "wizard" => "wizard",
            "archer" => "archer",
            "idoll" => "idol",
            "magician" => "magician",
            "soldier" => "soldier",
            _ => "",
        },
        Locale::Es => match id {
            "warrior" => "guerrero",
            "guardian" => "guardian",
            "thief" => "picaro",
            "priest" => "sacerdote",
            "wizard" => "mago",
            "archer" => "arquero",
            "idoll" => "idolo",
            "magician" => "magician",
            "soldier" => "soldado",
            _ => "",
        },
    }
}

pub fn class_id_for_slug(locale: Locale, slug: &str) -> Option<&'static str> {
    CLASS_IDS
        .iter()
        .copied()
        .find(|id| class_slug(locale, id) == slug)
}

pub fn class_id_for_any_slug(slug: &str) -> Option<&'static str> {
    LOCALES_CLASS_SLUGS.iter().copied().find(|id| {
        class_slug(Locale::Pt, id) == slug
            || class_slug(Locale::En, id) == slug
            || class_slug(Locale::Es, id) == slug
    })
}

const LOCALES_CLASS_SLUGS: [&str; 9] = CLASS_IDS;

pub fn switch_locale_path(page: &Page, from: Locale, to: Locale) -> String {
    match page {
        Page::Class(slug) => {
            if let Some(id) = class_id_for_slug(from, slug) {
                localized_path(to, &Page::Class(class_slug(to, id).to_string()))
            } else {
                localized_path(to, &Page::Home)
            }
        }
        other => localized_path(to, other),
    }
}

pub struct Messages {
    locales: HashMap<&'static str, Value>,
}

impl Messages {
    pub fn load() -> Self {
        let mut locales = HashMap::new();
        for (code, raw) in [
            ("pt", include_str!("../messages/pt.json")),
            ("en", include_str!("../messages/en.json")),
            ("es", include_str!("../messages/es.json")),
        ] {
            let value: Value = serde_json::from_str(raw).expect("valid message catalog");
            locales.insert(code, value);
        }
        Self { locales }
    }

    pub fn raw(&self, locale: Locale, key: &str) -> Option<&str> {
        let mut current = self.locales.get(locale.code())?;
        for segment in key.split('.') {
            current = current.get(segment)?;
        }
        current.as_str()
    }

    pub fn has(&self, locale: Locale, key: &str) -> bool {
        self.raw(locale, key).is_some()
    }

    pub fn t(&self, locale: Locale, key: &str) -> String {
        self.tf(locale, key, &[])
    }

    pub fn tf(&self, locale: Locale, key: &str, vars: &[(&str, &str)]) -> String {
        match self.raw(locale, key) {
            Some(template) => render_template(template, vars),
            None => key.to_string(),
        }
    }

    /// Interpolates a message that may contain an ICU plural for the variable `count_var`.
    pub fn t_plural(
        &self,
        locale: Locale,
        key: &str,
        count_var: &str,
        count: i64,
        extra: &[(&str, &str)],
    ) -> String {
        let Some(template) = self.raw(locale, key) else {
            return key.to_string();
        };
        let mut vars: Vec<(&str, String)> =
            extra.iter().map(|(k, v)| (*k, (*v).to_string())).collect();
        vars.push((count_var, count.to_string()));
        render_template_owned(template, &vars)
    }
}

fn render_template(template: &str, vars: &[(&str, &str)]) -> String {
    let owned: Vec<(&str, String)> = vars.iter().map(|(k, v)| (*k, (*v).to_string())).collect();
    render_template_owned(template, &owned)
}

fn render_template_owned(template: &str, vars: &[(&str, String)]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = find_closing_brace(after) else {
            out.push('{');
            rest = after;
            continue;
        };
        let expr = &after[..close];
        out.push_str(&evaluate_expr(expr, vars));
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    out
}

fn find_closing_brace(text: &str) -> Option<usize> {
    let mut depth = 0usize;
    for (index, ch) in text.char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                if depth == 0 {
                    return Some(index);
                }
                depth -= 1;
            }
            _ => {}
        }
    }
    None
}

fn evaluate_expr(expr: &str, vars: &[(&str, String)]) -> String {
    let trimmed = expr.trim();
    if let Some((name, args)) = trimmed.split_once(',') {
        let args = args.trim();
        if let Some(rest) = args.strip_prefix("plural,") {
            let count = vars
                .iter()
                .find(|(key, _)| *key == name.trim())
                .and_then(|(_, value)| value.parse::<i64>().ok())
                .unwrap_or(0);
            let branch = if count == 1 { "one" } else { "other" };
            if let Some(content) = pick_plural_branch(rest, branch) {
                return render_template_owned(&content.replace('#', &count.to_string()), vars);
            }
            return count.to_string();
        }
    }
    if trimmed == "#" {
        return "#".into();
    }
    vars.iter()
        .find(|(key, _)| *key == trimmed)
        .map(|(_, value)| value.clone())
        .unwrap_or_default()
}

fn pick_plural_branch(args: &str, wanted: &str) -> Option<String> {
    // args looks like: " one {# minuto} other {# minutos}" (possibly with =0 etc.)
    let mut rest = args;
    loop {
        rest = rest.trim_start_matches(|c: char| c.is_whitespace() || c == ',');
        if rest.is_empty() {
            return None;
        }
        // key runs until whitespace or '{'
        let key_len = rest
            .char_indices()
            .find(|(_, c)| c.is_whitespace() || *c == '{')
            .map(|(i, _)| i)
            .unwrap_or(rest.len());
        let key = &rest[..key_len];
        rest = &rest[key_len..];
        let open = rest.find('{')?;
        let after = &rest[open + 1..];
        let close = find_closing_brace(after)?;
        let body = &after[..close];
        rest = &after[close + 1..];
        if key == wanted || (wanted == "other" && key == "one" && rest.trim().is_empty()) {
            return Some(body.to_string());
        }
        if key == "other" && wanted == "other" {
            return Some(body.to_string());
        }
        // keep looking for the wanted branch; fall back to returning other below
        if key == "other" && wanted != "other" {
            return None;
        }
        let saved = body.to_string();
        if key == "other" {
            return Some(saved);
        }
    }
}

pub fn format_date(iso: &str, locale: Locale, medium: bool) -> String {
    let Ok(dt) = DateTime::parse_from_rfc3339(iso) else {
        return iso.chars().take(10).collect();
    };
    let dt = dt.naive_utc();
    use chrono::{Datelike, Timelike};
    let day = dt.day();
    let month = dt.month0() as usize;
    let year = dt.year();
    let months: [&str; 12] = match locale {
        Locale::Pt => [
            "jan.", "fev.", "mar.", "abr.", "mai.", "jun.", "jul.", "ago.", "set.", "out.", "nov.",
            "dez.",
        ],
        Locale::En => [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ],
        Locale::Es => [
            "ene.", "feb.", "mar.", "abr.", "may.", "jun.", "jul.", "ago.", "sept.", "oct.",
            "nov.", "dic.",
        ],
    };
    if medium {
        match locale {
            Locale::Pt | Locale::Es => format!("{day} de {} de {year}", months[month]),
            Locale::En => format!("{} {day}, {year}", months[month]),
        }
    } else {
        let hh = dt.hour();
        let mm = dt.minute();
        match locale {
            Locale::En => format!("{:02}/{day:02}/{year} {hh:02}:{mm:02}", dt.month()),
            _ => format!("{day:02}/{:02}/{year} {hh:02}:{mm:02}", dt.month()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn localized_paths_match_the_product_routes() {
        assert_eq!(localized_path(Locale::Pt, &Page::Home), "/pt");
        assert_eq!(localized_path(Locale::En, &Page::Account), "/en/account");
        assert_eq!(localized_path(Locale::Es, &Page::Play), "/es/jugar");
        assert_eq!(
            localized_path(Locale::Pt, &Page::Class("guerreiro".into())),
            "/pt/classes/guerreiro"
        );
        assert_eq!(
            localized_path(Locale::Es, &Page::Class("guerrero".into())),
            "/es/clases/guerrero"
        );
    }

    #[test]
    fn parses_the_same_pages_in_every_locale() {
        assert_eq!(parse_page(Locale::En, "sign-in"), Some(Page::Login));
        assert_eq!(
            parse_page(Locale::Es, "clases/guerrero"),
            Some(Page::Class("guerrero".into()))
        );
        assert_eq!(
            parse_page(Locale::Pt, "classes/ladino"),
            Some(Page::Class("ladino".into()))
        );
        assert_eq!(parse_page(Locale::Pt, "classes/warrior"), None);
        assert_eq!(parse_page(Locale::Pt, "nao-existe"), None);
    }

    #[test]
    fn messages_interpolate_and_pluralize() {
        let m = Messages::load();
        let hello = m.tf(Locale::Pt, "Client.welcome", &[("name", "Ana")]);
        assert_eq!(hello, "Bem-vindo, Ana.");
        let one = m.t_plural(Locale::Pt, "Auth.retryAfter", "minutes", 1, &[]);
        assert!(one.contains("1 minuto"));
        let many = m.t_plural(Locale::Pt, "Auth.retryAfter", "minutes", 5, &[]);
        assert!(many.contains("5 minutos"));
        let slots = m.t_plural(Locale::En, "Client.configured", "count", 2, &[]);
        assert!(slots.contains("2 configured"));
    }

    #[test]
    fn switch_locale_keeps_the_class() {
        let page = Page::Class("guerreiro".into());
        assert_eq!(
            switch_locale_path(&page, Locale::Pt, Locale::Es),
            "/es/clases/guerrero"
        );
    }
}

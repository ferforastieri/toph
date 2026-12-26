use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Boot {
    pub endpoint: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub certificate_digest: String,
    pub ticket: String,
    pub character: BootCharacter,
    pub server_id: String,
    pub server_name: String,
    pub locale: String,
    pub exit_url: String,
    #[serde(default)]
    pub labels: BootLabels,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BootCharacter {
    pub id: String,
    pub name: String,
    pub archetype: String,
    pub level: i64,
    pub hp_percent: i64,
    pub mana_percent: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BootLabels {
    #[serde(default = "default_unsupported")]
    pub unsupported: String,
    #[serde(default = "default_error")]
    pub error: String,
    #[serde(default = "default_retry")]
    pub retry: String,
    #[serde(default = "default_exit")]
    pub exit: String,
}

impl Default for BootLabels {
    fn default() -> Self {
        Self {
            unsupported: default_unsupported(),
            error: default_error(),
            retry: default_retry(),
            exit: default_exit(),
        }
    }
}

fn default_unsupported() -> String {
    "WebGL 2 indisponível neste navegador.".into()
}
fn default_error() -> String {
    "Não foi possível manter a conexão com o jogo.".into()
}
fn default_retry() -> String {
    "Tentar novamente".into()
}
fn default_exit() -> String {
    "Voltar à conta".into()
}

/// The ticket travels in the authenticated game channel, never in the URL.
pub fn valid_endpoint(endpoint: &str, production: bool) -> bool {
    let Ok(url) = url::Url::parse(endpoint) else {
        return false;
    };
    if !endpoint.starts_with("https://")
        || url.scheme() != "https"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.fragment().is_some()
        || url.query().is_some()
        || url.port() == Some(0)
        || endpoint.chars().any(|c| c.is_whitespace() || c == '\\')
    {
        return false;
    }
    match url.host() {
        None => false,
        Some(url::Host::Domain(name)) => {
            !production
                || !name
                    .trim_end_matches('.')
                    .split('.')
                    .next_back()
                    .is_some_and(|part| part == "localhost")
        }
        Some(url::Host::Ipv4(ip)) => !ip.is_unspecified() && (!production || !ip.is_loopback()),
        Some(url::Host::Ipv6(ip)) => !ip.is_unspecified() && (!production || !ip.is_loopback()),
    }
}

pub fn valid_digest(digest: &str) -> bool {
    digest.len() == 64 && digest.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Explicit overrides for existing realms. Unassigned realms stay on the primary node.
#[derive(Clone, Debug, Default)]
pub struct RealmRoutes(std::collections::BTreeMap<String, String>);
impl RealmRoutes {
    pub fn parse(raw: &str, production: bool) -> Result<Self, String> {
        let mut routes = Self::default();
        if raw.trim().is_empty() {
            return Ok(routes);
        }
        for pair in raw.split(';') {
            let (id, url) = pair
                .split_once('=')
                .ok_or("expected realm=https://host in GAME_REALM_ROUTES")?;
            let id = id.trim();
            let url = url.trim();
            if id.is_empty()
                || !id
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
                || !valid_endpoint(url, production)
                || routes.0.insert(id.into(), url.into()).is_some()
            {
                return Err("invalid or duplicate route in GAME_REALM_ROUTES".into());
            }
        }
        Ok(routes)
    }
    pub fn endpoint<'a>(&'a self, realm: &str, primary: &'a str) -> &'a str {
        self.0.get(realm).map_or(primary, String::as_str)
    }
    pub fn configured(&self) -> bool {
        !self.0.is_empty()
    }
    pub fn has_worker(&self, url: &str) -> bool {
        self.0.values().any(|u| u == url)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn routes_keep_the_primary_and_reject_invalid_overrides() {
        let routes = RealmRoutes::parse("beta=https://game.example:4443", true).unwrap();
        assert_eq!(routes.endpoint("beta", "main"), "https://game.example:4443");
        assert_eq!(routes.endpoint("other", "main"), "main");
        for raw in [
            "beta=http://host",
            "beta=https://host?q=1",
            "beta=https://a;beta=https://b",
            "x=https://localhost",
            "=https://game.example",
        ] {
            assert!(RealmRoutes::parse(raw, true).is_err());
        }
    }
    use super::*;
    #[test]
    fn transport_requires_https_and_rejects_embedded_credentials() {
        for bad in [
            "wss://game.invalid/ws",
            "ws://localhost",
            "https://host:0",
            "https://a:b@host",
            "https://host/#x",
            "https://host/?ticket=abc",
            "http://localhost",
        ] {
            assert!(!valid_endpoint(bad, false));
        }
        assert!(valid_endpoint("https://game.example:4433/toph", true));
        assert!(valid_endpoint("https://127.0.0.1:4433", false));
        assert!(!valid_endpoint("https://127.0.0.1:4433", true));
        assert!(valid_digest(&"ab".repeat(32)));
        assert!(!valid_digest(&"xy".repeat(32)));
        assert!(!valid_digest("ab"));
    }

    #[test]
    fn portal_and_client_share_the_same_boot_format() {
        let wire = serde_json::json!({
            "endpoint":"https://example.invalid","ticket":"test","serverId":"solmar","serverName":"Solmar",
            "character":{"id":"a","name":"Asta","archetype":"warrior","level":1,"hpPercent":100,"manaPercent":50},
            "locale":"pt","exitUrl":"/pt/conta"
        });
        let boot: Boot = serde_json::from_value(wire.clone()).unwrap();
        assert!(!boot.labels.error.is_empty());
        let mut out = serde_json::to_value(boot).unwrap();
        out.as_object_mut().unwrap().remove("labels");
        assert_eq!(out, wire);
    }
}

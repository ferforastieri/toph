use std::collections::BTreeMap;

use axum::http::{HeaderMap, Method, StatusCode};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Debug)]
pub struct ApiError {
    pub status: u16,
    pub code: String,
    pub retry_after: Option<u64>,
}

impl ApiError {
    pub fn new(status: u16, code: impl Into<String>) -> Self {
        Self {
            status,
            code: code.into(),
            retry_after: None,
        }
    }

    pub fn unavailable() -> Self {
        Self::new(503, "service_unavailable")
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub account_id: i64,
    pub user_name: String,
    pub role: String,
    pub status: String,
}

impl Account {
    pub fn is_admin(&self) -> bool {
        self.role == "Administrator"
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub access_token: String,
    pub expires_at: String,
    pub refresh_token: String,
    pub refresh_expires_at: String,
    pub account: Account,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Character {
    pub id: String,
    pub name: String,
    pub archetype: String,
    pub gender: String,
    pub level: i64,
    pub hp_percent: i64,
    pub mana_percent: i64,
    pub created_at: String,
    pub deletion_scheduled_at: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameServer {
    pub id: String,
    pub name: String,
    pub region: String,
    pub login_endpoint: String,
    pub available: bool,
    pub maintenance_message: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameTicket {
    pub ticket: String,
    pub expires_at: String,
    pub server: GameServer,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewsArticle {
    pub id: String,
    pub published_at: String,
    pub locale: String,
    pub category: String,
    pub title: String,
    pub body: String,
    pub scene: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewsPage {
    pub items: Vec<NewsArticle>,
    pub has_more: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientRelease {
    pub version: String,
    pub total_size: i64,
    pub launcher_url: String,
    pub published_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AdminOverview {
    pub accounts: i64,
    pub characters: i64,
    pub available_servers: i64,
    pub total_servers: i64,
    #[serde(default)]
    pub release: Option<ClientRelease>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminAccount {
    pub account_id: i64,
    pub user_name: String,
    pub role: String,
    pub status: String,
    pub suspension_reason: Option<String>,
    pub suspended_at: Option<String>,
    pub created_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminAccountPage {
    pub items: Vec<AdminAccount>,
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminAudit {
    pub id: i64,
    pub administrator_account_id: i64,
    pub action: String,
    pub target: String,
    pub details: String,
    pub created_at: String,
}

pub type StatsMap = BTreeMap<String, i64>;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BalanceProfile {
    pub revision: i64,
    pub stats: StatsMap,
    pub initial: StatsMap,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BalanceResponse {
    pub min: StatsMap,
    pub max: StatsMap,
    pub classes: BTreeMap<String, BalanceProfile>,
}

#[derive(Clone)]
pub struct Backend {
    pub http: reqwest::Client,
    pub base_url: String,
}

pub struct BackendResponse {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: String,
}

impl BackendResponse {
    pub fn ok(&self) -> bool {
        self.status.is_success()
    }

    pub fn error(&self) -> ApiError {
        api_error_from(self.status, &self.headers, &self.body)
    }

    pub fn json<T: DeserializeOwned>(&self) -> Result<T, ApiError> {
        if !self.ok() {
            return Err(self.error());
        }
        serde_json::from_str(&self.body)
            .map_err(|_| ApiError::new(self.status.as_u16(), "invalid_response"))
    }
}

pub fn api_error_from(status: StatusCode, headers: &HeaderMap, body: &str) -> ApiError {
    #[derive(Deserialize)]
    struct ErrorBody {
        error: String,
    }
    let code = serde_json::from_str::<ErrorBody>(body)
        .map(|parsed| parsed.error)
        .unwrap_or_else(|_| {
            if status.is_server_error() {
                "service_unavailable".into()
            } else {
                "invalid_request".into()
            }
        });
    let retry_after = headers
        .get("retry-after")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<u64>().ok());
    ApiError {
        status: status.as_u16(),
        code,
        retry_after,
    }
}

impl Backend {
    pub fn new(base_url: String) -> Self {
        let http = reqwest::Client::builder()
            .connect_timeout(std::time::Duration::from_secs(4))
            .timeout(std::time::Duration::from_secs(15))
            .build()
            .expect("reqwest client");
        Self {
            http,
            base_url: base_url.trim_end_matches('/').to_string(),
        }
    }

    pub async fn send(
        &self,
        method: Method,
        path: &str,
        bearer: Option<&str>,
        body: Option<&Value>,
        extra: &[(&str, String)],
    ) -> Result<BackendResponse, ApiError> {
        let url = format!("{}{}", self.base_url, path);
        let mut request = self.http.request(method, url);
        if let Some(token) = bearer {
            request = request.bearer_auth(token);
        }
        if let Some(body) = body {
            request = request.json(body);
        }
        for (name, value) in extra {
            request = request.header(*name, value);
        }
        let response = request.send().await.map_err(|_| ApiError::unavailable())?;
        let status = response.status();
        let headers = response.headers().clone();
        let body = response.text().await.map_err(|_| ApiError::unavailable())?;
        Ok(BackendResponse {
            status,
            headers,
            body,
        })
    }

    async fn get_json<T: DeserializeOwned>(
        &self,
        path: &str,
        bearer: Option<&str>,
    ) -> Result<T, ApiError> {
        self.send(Method::GET, path, bearer, None, &[])
            .await?
            .json()
    }

    pub async fn login(
        &self,
        user_name: &str,
        password: &str,
        client_ip: Option<&str>,
    ) -> Result<Session, ApiError> {
        let body = serde_json::json!({ "userName": user_name, "password": password });
        let extra = client_ip
            .map(|ip| vec![("cf-connecting-ip", ip.to_string())])
            .unwrap_or_default();
        let extra_refs: Vec<(&str, String)> = extra.into_iter().collect();
        self.send(
            Method::POST,
            "/v1/auth/login",
            None,
            Some(&body),
            &extra_refs,
        )
        .await?
        .json()
    }

    pub async fn register(
        &self,
        user_name: &str,
        password: &str,
        turnstile_token: Option<&str>,
        client_ip: Option<&str>,
    ) -> Result<Account, ApiError> {
        let body = serde_json::json!({
            "userName": user_name,
            "password": password,
            "turnstileToken": turnstile_token,
        });
        let extra = client_ip
            .map(|ip| vec![("cf-connecting-ip", ip.to_string())])
            .unwrap_or_default();
        let extra_refs: Vec<(&str, String)> = extra.into_iter().collect();
        self.send(Method::POST, "/v1/accounts", None, Some(&body), &extra_refs)
            .await?
            .json()
    }

    pub async fn refresh(&self, refresh_token: &str) -> Result<Session, ApiError> {
        let body = serde_json::json!({ "refreshToken": refresh_token });
        self.send(Method::POST, "/v1/auth/refresh", None, Some(&body), &[])
            .await?
            .json()
    }

    pub async fn logout(&self, refresh_token: &str) {
        let body = serde_json::json!({ "refreshToken": refresh_token });
        let _ = self
            .send(Method::POST, "/v1/auth/logout", None, Some(&body), &[])
            .await;
    }

    pub async fn me(&self, access_token: &str) -> Result<Account, ApiError> {
        self.get_json("/v1/auth/me", Some(access_token)).await
    }

    pub async fn characters(&self, access_token: &str) -> Result<Vec<Character>, ApiError> {
        self.get_json("/v1/account/characters", Some(access_token))
            .await
    }

    pub async fn create_character(
        &self,
        access_token: &str,
        name: &str,
        archetype: &str,
        gender: &str,
    ) -> Result<Character, ApiError> {
        let body = serde_json::json!({ "name": name, "archetype": archetype, "gender": gender });
        self.send(
            Method::POST,
            "/v1/account/characters",
            Some(access_token),
            Some(&body),
            &[],
        )
        .await?
        .json()
    }

    pub async fn delete_character(&self, access_token: &str, id: &str) -> Result<(), ApiError> {
        let response = self
            .send(
                Method::DELETE,
                &format!("/v1/account/characters/{}", urlencoding::encode(id)),
                Some(access_token),
                None,
                &[],
            )
            .await?;
        if response.ok() {
            Ok(())
        } else {
            Err(response.error())
        }
    }

    pub async fn restore_character(&self, access_token: &str, id: &str) -> Result<(), ApiError> {
        let body = serde_json::json!({});
        let response = self
            .send(
                Method::POST,
                &format!("/v1/account/characters/{}/restore", urlencoding::encode(id)),
                Some(access_token),
                Some(&body),
                &[],
            )
            .await?;
        if response.ok() {
            Ok(())
        } else {
            Err(response.error())
        }
    }

    pub async fn game_servers(&self) -> Result<Vec<GameServer>, ApiError> {
        self.get_json("/v1/game-servers", None).await
    }

    pub async fn game_ticket(
        &self,
        access_token: &str,
        server_id: &str,
    ) -> Result<GameTicket, ApiError> {
        let body = serde_json::json!({ "serverId": server_id });
        self.send(
            Method::POST,
            "/v1/game-tickets",
            Some(access_token),
            Some(&body),
            &[],
        )
        .await?
        .json()
    }

    pub async fn news(&self, locale: &str, page: u32) -> Result<NewsPage, ApiError> {
        self.get_json(
            &format!(
                "/v1/news?locale={}&page={page}",
                urlencoding::encode(locale)
            ),
            None,
        )
        .await
    }

    pub async fn latest_release(&self) -> Result<ClientRelease, ApiError> {
        self.get_json("/v1/client-releases/windows/latest", None)
            .await
    }

    // ----- administration -----

    pub async fn admin_overview(&self, access_token: &str) -> Result<AdminOverview, ApiError> {
        self.get_json("/v1/admin/overview", Some(access_token))
            .await
    }

    pub async fn admin_accounts(
        &self,
        access_token: &str,
        query: &str,
        page: u32,
    ) -> Result<AdminAccountPage, ApiError> {
        let path = format!(
            "/v1/admin/accounts?query={}&page={page}&pageSize=20",
            urlencoding::encode(query)
        );
        self.get_json(&path, Some(access_token)).await
    }

    pub async fn admin_characters(
        &self,
        access_token: &str,
        account_id: i64,
    ) -> Result<Vec<Character>, ApiError> {
        self.get_json(
            &format!("/v1/admin/accounts/{account_id}/characters"),
            Some(access_token),
        )
        .await
    }

    pub async fn admin_suspend(
        &self,
        access_token: &str,
        account_id: i64,
        reason: &str,
    ) -> Result<(), ApiError> {
        let body = serde_json::json!({ "reason": reason });
        let response = self
            .send(
                Method::POST,
                &format!("/v1/admin/accounts/{account_id}/suspend"),
                Some(access_token),
                Some(&body),
                &[],
            )
            .await?;
        if response.ok() {
            Ok(())
        } else {
            Err(response.error())
        }
    }

    pub async fn admin_restore(&self, access_token: &str, account_id: i64) -> Result<(), ApiError> {
        let body = serde_json::json!({});
        let response = self
            .send(
                Method::POST,
                &format!("/v1/admin/accounts/{account_id}/restore"),
                Some(access_token),
                Some(&body),
                &[],
            )
            .await?;
        if response.ok() {
            Ok(())
        } else {
            Err(response.error())
        }
    }

    pub async fn admin_delete_character(
        &self,
        access_token: &str,
        account_id: i64,
        character_id: &str,
    ) -> Result<(), ApiError> {
        let response = self
            .send(
                Method::DELETE,
                &format!(
                    "/v1/admin/accounts/{account_id}/characters/{}",
                    urlencoding::encode(character_id)
                ),
                Some(access_token),
                None,
                &[],
            )
            .await?;
        if response.ok() {
            Ok(())
        } else {
            Err(response.error())
        }
    }

    pub async fn admin_restore_character(
        &self,
        access_token: &str,
        account_id: i64,
        character_id: &str,
    ) -> Result<(), ApiError> {
        let body = serde_json::json!({});
        let response = self
            .send(
                Method::POST,
                &format!(
                    "/v1/admin/accounts/{account_id}/characters/{}/restore",
                    urlencoding::encode(character_id)
                ),
                Some(access_token),
                Some(&body),
                &[],
            )
            .await?;
        if response.ok() {
            Ok(())
        } else {
            Err(response.error())
        }
    }

    pub async fn admin_create_realm(
        &self,
        access_token: &str,
        name: &str,
        region: &str,
    ) -> Result<(), ApiError> {
        let body = serde_json::json!({ "name": name, "region": region });
        let response = self
            .send(
                Method::POST,
                "/v1/admin/game-servers",
                Some(access_token),
                Some(&body),
                &[],
            )
            .await?;
        if response.ok() {
            Ok(())
        } else {
            Err(response.error())
        }
    }

    pub async fn admin_maintenance(
        &self,
        access_token: &str,
        server_id: &str,
        enabled: bool,
        message: Option<&str>,
    ) -> Result<(), ApiError> {
        let body = serde_json::json!({ "enabled": enabled, "message": message });
        let response = self
            .send(
                Method::PUT,
                &format!(
                    "/v1/admin/game-servers/{}/maintenance",
                    urlencoding::encode(server_id)
                ),
                Some(access_token),
                Some(&body),
                &[],
            )
            .await?;
        if response.ok() {
            Ok(())
        } else {
            Err(response.error())
        }
    }

    pub async fn admin_audit(&self, access_token: &str) -> Result<Vec<AdminAudit>, ApiError> {
        self.get_json("/v1/admin/audit?take=30", Some(access_token))
            .await
    }

    pub async fn admin_balance(&self, access_token: &str) -> Result<BalanceResponse, ApiError> {
        self.get_json("/v1/admin/balance", Some(access_token)).await
    }

    pub async fn admin_update_balance(
        &self,
        access_token: &str,
        class_id: &str,
        revision: i64,
        stats: &StatsMap,
        reason: &str,
    ) -> Result<(), ApiError> {
        let body = serde_json::json!({ "revision": revision, "stats": stats, "reason": reason });
        let response = self
            .send(
                Method::PUT,
                &format!("/v1/admin/balance/{}", urlencoding::encode(class_id)),
                Some(access_token),
                Some(&body),
                &[],
            )
            .await?;
        if response.ok() {
            Ok(())
        } else {
            Err(response.error())
        }
    }

    pub async fn admin_publish_news(
        &self,
        access_token: &str,
        article: &Value,
    ) -> Result<(), ApiError> {
        let response = self
            .send(
                Method::POST,
                "/v1/admin/news",
                Some(access_token),
                Some(article),
                &[],
            )
            .await?;
        if response.ok() {
            Ok(())
        } else {
            Err(response.error())
        }
    }

    pub async fn admin_edit_news(
        &self,
        access_token: &str,
        id: &str,
        article: &Value,
    ) -> Result<(), ApiError> {
        let response = self
            .send(
                Method::PUT,
                &format!("/v1/admin/news/{}", urlencoding::encode(id)),
                Some(access_token),
                Some(article),
                &[],
            )
            .await?;
        if response.ok() {
            Ok(())
        } else {
            Err(response.error())
        }
    }

    pub async fn admin_delete_news(&self, access_token: &str, id: &str) -> Result<(), ApiError> {
        let response = self
            .send(
                Method::DELETE,
                &format!("/v1/admin/news/{}", urlencoding::encode(id)),
                Some(access_token),
                None,
                &[],
            )
            .await?;
        if response.ok() {
            Ok(())
        } else {
            Err(response.error())
        }
    }
}

pub fn format_bytes(bytes: i64) -> String {
    let value = bytes.max(0) as f64;
    if value < 1024.0 * 1024.0 {
        format!("{} KB", (value / 1024.0).ceil() as i64)
    } else if value < 1024.0 * 1024.0 * 1024.0 {
        format!("{:.1} MB", value / (1024.0 * 1024.0))
    } else {
        format!("{:.1} GB", value / (1024.0 * 1024.0 * 1024.0))
    }
}

pub const BALANCE_GROUPS: [(&str, [&str; 8]); 4] = [
    (
        "resources",
        [
            "maxHp",
            "maxMana",
            "hpRegen",
            "manaRegen",
            "manaCost",
            "growth",
            "",
            "",
        ],
    ),
    (
        "offense",
        [
            "physicalAttack",
            "magicAttack",
            "accuracy",
            "crit",
            "critDamage",
            "intervalMs",
            "range",
            "",
        ],
    ),
    (
        "defense",
        [
            "physicalDefense",
            "magicDefense",
            "evasion",
            "critEvasion",
            "critReduction",
            "",
            "",
            "",
        ],
    ),
    (
        "hunting",
        [
            "damageBoost",
            "damageReduction",
            "skillBoost",
            "skillReduction",
            "monsterBoost",
            "monsterReduction",
            "xpBoost",
            "extraDrop",
        ],
    ),
];

pub const BALANCE_STAT_KEYS: [&str; 26] = [
    "maxHp",
    "maxMana",
    "hpRegen",
    "manaRegen",
    "manaCost",
    "growth",
    "physicalAttack",
    "magicAttack",
    "accuracy",
    "crit",
    "critDamage",
    "intervalMs",
    "range",
    "physicalDefense",
    "magicDefense",
    "evasion",
    "critEvasion",
    "critReduction",
    "damageBoost",
    "damageReduction",
    "skillBoost",
    "skillReduction",
    "monsterBoost",
    "monsterReduction",
    "xpBoost",
    "extraDrop",
];

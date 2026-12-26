mod admin;
mod auth;
mod characters;
mod news;
mod public;
mod realms;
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

pub use toph_protocol::{
    AccountResponse as Account, CharacterResponse as Character, GameServerResponse as GameServer,
    GameTicketResponse as GameTicket, LoginResponse as Session,
};

pub trait AccountPermissions {
    fn is_admin(&self) -> bool;
}

impl AccountPermissions for Account {
    fn is_admin(&self) -> bool {
        self.role == "Administrator"
    }
}

pub use toph_protocol::{
    AdministrationAccountPageResponse as AdminAccountPage,
    AdministrationAccountResponse as AdminAccount, AdministrationAuditResponse as AdminAudit,
    AdministrationOverviewResponse as AdminOverview, ClientReleaseResponse as ClientRelease,
    NewsPage, NewsResponse as NewsArticle,
};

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

pub mod config;
pub mod storage;

use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::header::{
    ACCEPT_RANGES, AUTHORIZATION, CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_LENGTH,
    CONTENT_RANGE, CONTENT_TYPE, ETAG, RANGE, RETRY_AFTER,
};
use axum::http::{HeaderMap, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::any;
use serde_json::json;
use toph_protocol::ErrorResponse;
use toph_releases::{ReleaseError, verify_download_token};
use toph_security::RateLimiter;

use crate::config::DownloadConfig;
use crate::storage::{Storage, StorageError};

#[derive(Clone)]
pub struct DownloadState {
    pub config: Arc<DownloadConfig>,
    pub storage: Storage,
    pub rate_limiter: RateLimiter,
}

impl DownloadState {
    pub fn new(config: DownloadConfig) -> Self {
        let config = Arc::new(config);
        let storage = Storage::new(config.clone());
        let rate_limiter = RateLimiter::new(config.rate_limit_per_minute, Duration::from_secs(60));
        Self {
            config,
            storage,
            rate_limiter,
        }
    }
}

pub fn build_app(state: DownloadState) -> Router {
    Router::new()
        .route("/health/live", any(health_live))
        .route("/health/ready", any(health_ready))
        .route("/channels/alpha.json", any(channel))
        .route("/releases/{sha}/launcher/TophLauncher.exe", any(launcher))
        .route("/releases/{sha}/client/{*path}", any(client_file))
        .with_state(state)
}

async fn health_live(State(_state): State<DownloadState>) -> impl IntoResponse {
    axum::Json(json!({"status": "ok"}))
}

async fn health_ready(State(state): State<DownloadState>) -> Response {
    if state.storage.is_configured() {
        axum::Json(json!({"status": "ready"})).into_response()
    } else {
        error_response(StatusCode::SERVICE_UNAVAILABLE, "storage_unavailable")
    }
}

fn error_response(status: StatusCode, code: &str) -> Response {
    (
        status,
        [(CACHE_CONTROL, "no-store")],
        axum::Json(ErrorResponse {
            error: code.to_string(),
        }),
    )
        .into_response()
}

fn check_method(method: &Method) -> Result<bool, Response> {
    match *method {
        Method::GET => Ok(false),
        Method::HEAD => Ok(true),
        _ => Err(error_response(
            StatusCode::METHOD_NOT_ALLOWED,
            "method_not_allowed",
        )),
    }
}

fn client_ip(headers: &HeaderMap) -> String {
    for name in ["cf-connecting-ip", "x-forwarded-for"] {
        if let Some(value) = headers.get(name).and_then(|value| value.to_str().ok()) {
            let first = value.split(',').next().unwrap_or("").trim();
            if !first.is_empty() {
                return first.to_string();
            }
        }
    }
    "local".to_string()
}

fn check_rate(state: &DownloadState, key: &str) -> Result<(), Response> {
    match state.rate_limiter.check(key) {
        Ok(()) => Ok(()),
        Err(retry_after) => {
            let mut response = error_response(StatusCode::TOO_MANY_REQUESTS, "rate_limited");
            if let Ok(value) = retry_after.to_string().parse() {
                response.headers_mut().insert(RETRY_AFTER, value);
            }
            if let Ok(value) = state.rate_limiter.limit().to_string().parse() {
                response.headers_mut().insert("ratelimit-limit", value);
            }
            Err(response)
        }
    }
}

fn is_valid_sha(sha: &str) -> bool {
    sha.len() == 40
        && sha
            .chars()
            .all(|character| character.is_ascii_hexdigit() && !character.is_ascii_uppercase())
}

fn is_safe_relative_path(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('/')
        && !path.contains('\\')
        && !path.contains('\0')
        && path
            .split('/')
            .all(|segment| !segment.is_empty() && segment != "." && segment != "..")
}

async fn forward_object(
    state: &DownloadState,
    method: Method,
    key: &str,
    headers: &HeaderMap,
    cache_control: &str,
    extra_headers: &[(&'static str, &'static str)],
) -> Result<Response, Response> {
    let range = headers.get(RANGE).and_then(|value| value.to_str().ok());
    let is_head = method == Method::HEAD;
    let upstream = match state.storage.object(method, key, range).await {
        Ok(response) => response,
        Err(StorageError::Unavailable) => {
            return Err(error_response(
                StatusCode::SERVICE_UNAVAILABLE,
                "storage_unavailable",
            ));
        }
        Err(StorageError::RequestFailed) => {
            return Err(error_response(StatusCode::BAD_GATEWAY, "upstream_error"));
        }
    };
    let status = upstream.status();
    if status == reqwest::StatusCode::NOT_FOUND {
        return Err(error_response(StatusCode::NOT_FOUND, "not_found"));
    }
    if !status.is_success() && status != reqwest::StatusCode::PARTIAL_CONTENT {
        return Err(error_response(StatusCode::BAD_GATEWAY, "upstream_error"));
    }
    let upstream_headers = upstream.headers().clone();
    let mut response = Response::builder()
        .status(StatusCode::from_u16(status.as_u16()).unwrap_or(StatusCode::OK))
        .body(if is_head {
            Body::empty()
        } else {
            Body::from_stream(upstream.bytes_stream())
        })
        .map_err(|_| error_response(StatusCode::INTERNAL_SERVER_ERROR, "internal_error"))?;
    let response_headers = response.headers_mut();
    response_headers.insert(
        CACHE_CONTROL,
        cache_control.parse().expect("valid cache control"),
    );
    response_headers.insert(ACCEPT_RANGES, "bytes".parse().expect("valid accept ranges"));
    for (source, target) in [
        (reqwest::header::CONTENT_TYPE, CONTENT_TYPE),
        (reqwest::header::CONTENT_LENGTH, CONTENT_LENGTH),
        (reqwest::header::CONTENT_RANGE, CONTENT_RANGE),
        (reqwest::header::ETAG, ETAG),
    ] {
        if let Some(value) = upstream_headers.get(source) {
            response_headers.insert(target, value.clone());
        }
    }
    for (name, value) in extra_headers {
        response_headers.insert(*name, value.parse().expect("valid static header"));
    }
    Ok(response)
}

async fn channel(
    State(state): State<DownloadState>,
    method: Method,
    headers: HeaderMap,
) -> Response {
    let head = match check_method(&method) {
        Ok(head) => head,
        Err(response) => return response,
    };
    if let Err(response) = check_rate(&state, &format!("public:{}:channel", client_ip(&headers))) {
        return response;
    }
    match forward_object(
        &state,
        if head { Method::HEAD } else { Method::GET },
        "channels/alpha.json",
        &headers,
        "public, max-age=30, must-revalidate",
        &[],
    )
    .await
    {
        Ok(response) => response,
        Err(response) => response,
    }
}

async fn launcher(
    State(state): State<DownloadState>,
    Path(sha): Path<String>,
    method: Method,
    headers: HeaderMap,
) -> Response {
    let head = match check_method(&method) {
        Ok(head) => head,
        Err(response) => return response,
    };
    if !is_valid_sha(&sha) {
        return error_response(StatusCode::NOT_FOUND, "not_found");
    }
    if let Err(response) = check_rate(&state, &format!("public:{}:launcher", client_ip(&headers))) {
        return response;
    }
    let key = format!("releases/{sha}/launcher/TophLauncher.exe");
    match forward_object(
        &state,
        if head { Method::HEAD } else { Method::GET },
        &key,
        &headers,
        "public, max-age=31536000, immutable",
        &[
            (
                CONTENT_TYPE.as_str(),
                "application/vnd.microsoft.portable-executable",
            ),
            (
                CONTENT_DISPOSITION.as_str(),
                "attachment; filename=\"TophLauncher.exe\"",
            ),
        ],
    )
    .await
    {
        Ok(response) => response,
        Err(response) => response,
    }
}

async fn client_file(
    State(state): State<DownloadState>,
    Path((sha, path)): Path<(String, String)>,
    method: Method,
    headers: HeaderMap,
) -> Response {
    let head = match check_method(&method) {
        Ok(head) => head,
        Err(response) => return response,
    };
    if !is_valid_sha(&sha) || !is_safe_relative_path(&path) {
        return error_response(StatusCode::NOT_FOUND, "not_found");
    }
    let authorization = headers
        .get(AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let Some(token) = authorization else {
        return error_response(StatusCode::UNAUTHORIZED, "download_authorization_required");
    };
    let claims = match verify_download_token(token, &state.config.download_signing_key, &sha) {
        Ok(claims) => claims,
        Err(ReleaseError::Token) => {
            return error_response(StatusCode::FORBIDDEN, "invalid_download_authorization");
        }
        Err(_) => {
            return error_response(
                StatusCode::SERVICE_UNAVAILABLE,
                "download_authorization_unavailable",
            );
        }
    };
    if let Err(response) = check_rate(&state, &format!("client:{}:{sha}", claims.sub)) {
        return response;
    }
    let key = format!("releases/{sha}/client/{path}");
    match forward_object(
        &state,
        if head { Method::HEAD } else { Method::GET },
        &key,
        &headers,
        "public, max-age=31536000, immutable",
        &[],
    )
    .await
    {
        Ok(response) => response,
        Err(response) => response,
    }
}

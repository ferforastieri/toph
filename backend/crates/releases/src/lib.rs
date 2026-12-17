use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use toph_security::{decode_hs256, encode_hs256};

pub const DOWNLOAD_AUDIENCE: &str = "toph-downloads";
pub const DOWNLOAD_TOKEN_TTL_SECONDS: i64 = 600;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientReleaseChannel {
    pub version: String,
    pub total_size: i64,
    pub manifest_url: String,
    pub signature_url: String,
    pub files_base_url: String,
    pub launcher_url: String,
    pub published_at: String,
}

#[derive(Debug, Error)]
pub enum ReleaseError {
    #[error("client_release_unavailable")]
    NotFound,
    #[error("client_release_service_unavailable")]
    Unavailable,
    #[error("invalid_client_release")]
    InvalidRelease,
    #[error("invalid_download_signing_key")]
    InvalidSigningKey,
    #[error("download_token_error")]
    Token,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadClaims {
    pub sub: String,
    pub ver: String,
    pub aud: String,
    pub iat: i64,
    pub exp: i64,
}

pub fn validate_channel(channel: &ClientReleaseChannel) -> Result<(), ReleaseError> {
    if !is_version(&channel.version)
        || channel.total_size <= 0
        || !is_public_url(&channel.manifest_url)
        || !is_public_url(&channel.signature_url)
        || !is_public_url(&channel.files_base_url)
        || !is_public_url(&channel.launcher_url)
    {
        return Err(ReleaseError::InvalidRelease);
    }
    Ok(())
}

fn is_version(value: &str) -> bool {
    value.len() == 40
        && value
            .chars()
            .all(|character| character.is_ascii_hexdigit() && !character.is_ascii_uppercase())
}

fn is_public_url(value: &str) -> bool {
    let Ok(url) = reqwest::Url::parse(value) else {
        return false;
    };
    if url.host_str().is_none() {
        return false;
    }
    match url.scheme() {
        "https" => true,
        "http" => matches!(url.host_str(), Some("localhost" | "127.0.0.1")),
        _ => false,
    }
}

pub async fn fetch_channel(
    client: &reqwest::Client,
    url: &str,
) -> Result<ClientReleaseChannel, ReleaseError> {
    if url.trim().is_empty() {
        return Err(ReleaseError::NotFound);
    }
    let response = client
        .get(url)
        .timeout(std::time::Duration::from_secs(10))
        .send()
        .await
        .map_err(|_| ReleaseError::Unavailable)?;
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Err(ReleaseError::NotFound);
    }
    if !response.status().is_success() {
        return Err(ReleaseError::Unavailable);
    }
    let channel = response
        .json::<ClientReleaseChannel>()
        .await
        .map_err(|_| ReleaseError::Unavailable)?;
    validate_channel(&channel)?;
    Ok(channel)
}

pub fn decode_download_key(encoded_key: &str) -> Result<Vec<u8>, ReleaseError> {
    let decoded = STANDARD
        .decode(encoded_key.trim())
        .or_else(|_| base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(encoded_key.trim()))
        .or_else(|_| base64::engine::general_purpose::URL_SAFE.decode(encoded_key.trim()))
        .map_err(|_| ReleaseError::InvalidSigningKey)?;
    if decoded.len() != 32 {
        return Err(ReleaseError::InvalidSigningKey);
    }
    Ok(decoded)
}

pub fn issue_download_token(
    encoded_key: &str,
    account_id: i64,
    version: &str,
) -> Result<(String, String), ReleaseError> {
    let key = decode_download_key(encoded_key)?;
    let now = Utc::now();
    let expires_at = now + Duration::seconds(DOWNLOAD_TOKEN_TTL_SECONDS);
    let claims = DownloadClaims {
        sub: account_id.to_string(),
        ver: version.to_string(),
        aud: DOWNLOAD_AUDIENCE.to_string(),
        iat: now.timestamp(),
        exp: expires_at.timestamp(),
    };
    let token = encode_hs256(&claims, &key).map_err(|_| ReleaseError::Token)?;
    Ok((
        token,
        expires_at.to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
    ))
}

pub fn verify_download_token(
    token: &str,
    encoded_key: &str,
    expected_version: &str,
) -> Result<DownloadClaims, ReleaseError> {
    let key = decode_download_key(encoded_key)?;
    let claims: DownloadClaims =
        decode_hs256(token, &key, DOWNLOAD_AUDIENCE).map_err(|_| ReleaseError::Token)?;
    if claims.ver != expected_version || claims.sub.is_empty() {
        return Err(ReleaseError::Token);
    }
    Ok(claims)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key() -> String {
        STANDARD.encode([7_u8; 32])
    }

    #[test]
    fn download_token_roundtrip_and_version_pin() {
        let version = "a".repeat(40);
        let (token, _) = issue_download_token(&key(), 42, &version).unwrap();
        let claims = verify_download_token(&token, &key(), &version).unwrap();
        assert_eq!(claims.sub, "42");
        assert_eq!(claims.ver, version);
        assert!(verify_download_token(&token, &key(), &"b".repeat(40)).is_err());
        assert!(verify_download_token(&token, &STANDARD.encode([8_u8; 32]), &version).is_err());
    }

    #[test]
    fn rejects_invalid_signing_keys() {
        assert!(decode_download_key("not-base64").is_err());
        assert!(decode_download_key(&STANDARD.encode([1_u8; 16])).is_err());
        assert!(decode_download_key(&key()).is_ok());
    }

    #[test]
    fn validates_release_channel_urls_and_version() {
        let channel = ClientReleaseChannel {
            version: "a".repeat(40),
            total_size: 1234,
            manifest_url: "https://downloads.example.com/manifest.json".into(),
            signature_url: "https://downloads.example.com/manifest.sig".into(),
            files_base_url: "https://downloads.example.com/files/".into(),
            launcher_url: "https://downloads.example.com/launcher.exe".into(),
            published_at: "2026-01-01T00:00:00Z".into(),
        };
        assert!(validate_channel(&channel).is_ok());
        let mut invalid = channel.clone();
        invalid.total_size = 0;
        assert!(validate_channel(&invalid).is_err());
        let mut insecure = channel;
        insecure.manifest_url = "http://example.com/manifest.json".into();
        assert!(validate_channel(&insecure).is_err());
    }
}

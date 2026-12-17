use std::sync::Arc;

use chrono::Utc;
use hmac::{Hmac, Mac};
use reqwest::{Client, Method, Response};
use sha2::{Digest, Sha256};
use thiserror::Error;

use crate::config::DownloadConfig;

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("storage_unavailable")]
    Unavailable,
    #[error("storage_request_failed")]
    RequestFailed,
}

#[derive(Clone)]
pub struct Storage {
    client: Client,
    config: Arc<DownloadConfig>,
}

impl Storage {
    pub fn new(config: Arc<DownloadConfig>) -> Self {
        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .unwrap_or_else(|_| Client::new());
        Self { client, config }
    }

    pub fn is_configured(&self) -> bool {
        self.config.upstream_base_url.is_some()
            || (self.config.r2_endpoint.is_some()
                && self.config.r2_access_key_id.is_some()
                && self.config.r2_secret_access_key.is_some())
    }

    pub async fn object(
        &self,
        method: Method,
        key: &str,
        range: Option<&str>,
    ) -> Result<Response, StorageError> {
        if let Some(base) = self.config.upstream_base_url.as_deref() {
            let url = format!(
                "{}/{}",
                base.trim_end_matches('/'),
                key.trim_start_matches('/')
            );
            let mut request = self.client.request(method, url);
            if let Some(range) = range {
                request = request.header(reqwest::header::RANGE, range);
            }
            return request
                .send()
                .await
                .map_err(|_| StorageError::RequestFailed);
        }

        let (Some(endpoint), Some(access_key), Some(secret_key)) = (
            self.config.r2_endpoint.as_deref(),
            self.config.r2_access_key_id.as_deref(),
            self.config.r2_secret_access_key.as_deref(),
        ) else {
            return Err(StorageError::Unavailable);
        };

        let encoded_key = encode_path(key);
        let canonical_uri = format!("/{}/{}", self.config.r2_bucket, encoded_key);
        let url = format!("{}{}", endpoint.trim_end_matches('/'), canonical_uri);
        let parsed = reqwest::Url::parse(&url).map_err(|_| StorageError::Unavailable)?;
        let host = match (parsed.host_str(), parsed.port()) {
            (Some(host), Some(port)) => format!("{host}:{port}"),
            (Some(host), None) => host.to_string(),
            _ => return Err(StorageError::Unavailable),
        };
        let now = Utc::now();
        let amz_date = now.format("%Y%m%dT%H%M%SZ").to_string();
        let date_stamp = now.format("%Y%m%d").to_string();
        let payload_hash = "UNSIGNED-PAYLOAD";
        let method_name = method.as_str();
        let canonical_headers =
            format!("host:{host}\nx-amz-content-sha256:{payload_hash}\nx-amz-date:{amz_date}\n");
        let signed_headers = "host;x-amz-content-sha256;x-amz-date";
        let canonical_request = format!(
            "{method_name}\n{canonical_uri}\n\n{canonical_headers}\n{signed_headers}\n{payload_hash}"
        );
        let scope = format!("{date_stamp}/{}/s3/aws4_request", self.config.r2_region);
        let string_to_sign = format!(
            "AWS4-HMAC-SHA256\n{amz_date}\n{scope}\n{}",
            hex::encode(Sha256::digest(canonical_request.as_bytes()))
        );
        let signing_key = signing_key(secret_key, &date_stamp, &self.config.r2_region);
        let signature = hex::encode(hmac_sha256(&signing_key, string_to_sign.as_bytes()));
        let authorization = format!(
            "AWS4-HMAC-SHA256 Credential={access_key}/{scope}, SignedHeaders={signed_headers}, Signature={signature}"
        );

        let mut request = self
            .client
            .request(method, url)
            .header("x-amz-date", amz_date)
            .header("x-amz-content-sha256", payload_hash)
            .header("authorization", authorization);
        if let Some(range) = range {
            request = request.header(reqwest::header::RANGE, range);
        }
        request
            .send()
            .await
            .map_err(|_| StorageError::RequestFailed)
    }
}

fn signing_key(secret: &str, date_stamp: &str, region: &str) -> Vec<u8> {
    let k_date = hmac_sha256(format!("AWS4{secret}").as_bytes(), date_stamp.as_bytes());
    let k_region = hmac_sha256(&k_date, region.as_bytes());
    let k_service = hmac_sha256(&k_region, b"s3");
    hmac_sha256(&k_service, b"aws4_request")
}

fn hmac_sha256(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut mac = HmacSha256::new_from_slice(key).expect("HMAC accepts any key length");
    mac.update(data);
    mac.finalize().into_bytes().to_vec()
}

fn encode_path(key: &str) -> String {
    key.split('/')
        .map(|segment| {
            let mut encoded = String::new();
            for byte in segment.as_bytes() {
                match byte {
                    b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                        encoded.push(*byte as char);
                    }
                    _ => encoded.push_str(&format!("%{byte:02X}")),
                }
            }
            encoded
        })
        .collect::<Vec<_>>()
        .join("/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_encoding_keeps_segments_and_escapes_specials() {
        assert_eq!(
            encode_path("releases/abc/files/hello world.txt"),
            "releases/abc/files/hello%20world.txt"
        );
        assert_eq!(encode_path("channels/alpha.json"), "channels/alpha.json");
    }

    #[test]
    fn signing_key_is_deterministic() {
        let first = signing_key("secret", "20260101", "auto");
        let second = signing_key("secret", "20260101", "auto");
        assert_eq!(first, second);
        assert_ne!(first, signing_key("secret", "20260102", "auto"));
    }
}

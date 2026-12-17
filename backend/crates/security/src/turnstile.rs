use reqwest::Client;
use serde::Deserialize;

const DEFAULT_VERIFY_URL: &str = "https://challenges.cloudflare.com/turnstile/v0/siteverify";

#[derive(Debug, Clone)]
pub struct TurnstileVerifier {
    client: Client,
    secret: Option<String>,
    verify_url: String,
    allow_without_secret: bool,
}

#[derive(Debug, Deserialize)]
struct TurnstileResponse {
    #[serde(default)]
    success: bool,
}

impl TurnstileVerifier {
    pub fn new(
        secret: Option<String>,
        verify_url: Option<String>,
        allow_without_secret: bool,
    ) -> Self {
        Self {
            client: Client::builder()
                .timeout(std::time::Duration::from_secs(5))
                .build()
                .unwrap_or_else(|_| Client::new()),
            secret: secret.filter(|value| !value.trim().is_empty()),
            verify_url: verify_url.unwrap_or_else(|| DEFAULT_VERIFY_URL.to_string()),
            allow_without_secret,
        }
    }

    pub async fn verify(&self, token: Option<&str>, remote_ip: Option<&str>) -> bool {
        let Some(secret) = self.secret.as_deref() else {
            return self.allow_without_secret;
        };
        let Some(token) = token.map(str::trim).filter(|value| !value.is_empty()) else {
            return false;
        };
        let mut form = vec![("secret", secret), ("response", token)];
        if let Some(ip) = remote_ip.filter(|value| !value.is_empty()) {
            form.push(("remoteip", ip));
        }
        let response = match self.client.post(&self.verify_url).form(&form).send().await {
            Ok(response) if response.status().is_success() => response,
            _ => return false,
        };
        response
            .json::<TurnstileResponse>()
            .await
            .map(|payload| payload.success)
            .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_without_secret_only_when_configured() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        assert!(rt.block_on(TurnstileVerifier::new(None, None, true).verify(None, None)));
        assert!(!rt.block_on(TurnstileVerifier::new(None, None, false).verify(None, None)));
    }
}

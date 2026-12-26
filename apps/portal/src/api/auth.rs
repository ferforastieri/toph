use super::*;

impl Backend {
    pub async fn login(
        &self,
        user_name: &str,
        password: &str,
        client_ip: Option<&str>,
    ) -> Result<Session, ApiError> {
        let body = serde_json::json!(toph_protocol::LoginRequest {
            user_name: user_name.into(),
            password: password.into()
        });
        let extra = client_ip
            .map(|ip| vec![("cf-connecting-ip", ip.to_string())])
            .unwrap_or_default();
        self.send(Method::POST, "/v1/auth/login", None, Some(&body), &extra)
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
        let body = serde_json::json!(toph_protocol::RegisterAccountRequest {
            user_name: user_name.into(),
            password: password.into(),
            turnstile_token: turnstile_token.map(str::to_owned)
        });
        let extra = client_ip
            .map(|ip| vec![("cf-connecting-ip", ip.to_string())])
            .unwrap_or_default();
        self.send(Method::POST, "/v1/accounts", None, Some(&body), &extra)
            .await?
            .json()
    }

    pub async fn refresh(&self, refresh_token: &str) -> Result<Session, ApiError> {
        let body = serde_json::json!(toph_protocol::RefreshTokenRequest {
            refresh_token: refresh_token.into()
        });
        self.send(Method::POST, "/v1/auth/refresh", None, Some(&body), &[])
            .await?
            .json()
    }

    pub async fn logout(&self, refresh_token: &str) {
        let body = serde_json::json!(toph_protocol::LogoutRequest {
            refresh_token: Some(refresh_token.into())
        });
        let _ = self
            .send(Method::POST, "/v1/auth/logout", None, Some(&body), &[])
            .await;
    }

    pub async fn me(&self, access_token: &str) -> Result<Account, ApiError> {
        self.get_json("/v1/auth/me", Some(access_token)).await
    }
}

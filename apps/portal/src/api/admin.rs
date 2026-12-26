use super::*;

impl Backend {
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
}

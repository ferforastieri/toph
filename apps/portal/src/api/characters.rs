use super::*;

impl Backend {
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
        let body = serde_json::json!(toph_protocol::CreateCharacterRequest {
            name: name.into(),
            archetype: archetype.into(),
            gender: gender.into()
        });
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
}

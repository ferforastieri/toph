use super::*;

impl Backend {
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

use super::*;

impl Backend {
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
}

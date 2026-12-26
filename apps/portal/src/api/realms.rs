use super::*;

impl Backend {
    pub async fn game_servers(&self) -> Result<Vec<GameServer>, ApiError> {
        self.get_json("/v1/game-servers", None).await
    }

    pub async fn game_ticket(
        &self,
        access_token: &str,
        server_id: &str,
    ) -> Result<GameTicket, ApiError> {
        let body = serde_json::json!(toph_protocol::GameTicketRequest {
            server_id: server_id.into()
        });
        self.send(
            Method::POST,
            "/v1/game-tickets",
            Some(access_token),
            Some(&body),
            &[],
        )
        .await?
        .json()
    }
}

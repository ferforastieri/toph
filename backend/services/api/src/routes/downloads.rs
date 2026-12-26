use super::*;

pub(super) async fn fetch_release(
    state: &AppState,
) -> Result<toph_releases::ClientReleaseChannel, ApiError> {
    let Some(url) = state.config.release_channel_url.as_deref() else {
        return Err(ApiError::not_found("client_release_unavailable"));
    };
    fetch_channel(&state.http, url)
        .await
        .map_err(|error| match error {
            ReleaseError::NotFound => ApiError::not_found("client_release_unavailable"),
            ReleaseError::InvalidRelease => ApiError::unavailable("invalid_client_release"),
            ReleaseError::Unavailable => {
                ApiError::unavailable("client_release_service_unavailable")
            }
            _ => ApiError::unavailable("client_release_service_unavailable"),
        })
}

pub async fn latest_release(
    State(state): State<AppState>,
) -> Result<Json<ClientReleaseResponse>, ApiError> {
    let channel = fetch_release(&state).await?;
    Ok(Json(release_response(&channel)))
}

pub async fn create_download_session(
    State(state): State<AppState>,
    AuthAccount(account): AuthAccount,
) -> Result<Json<ClientDownloadSessionResponse>, ApiError> {
    let channel = fetch_release(&state).await?;
    let (access_token, expires_at) = issue_download_token(
        &state.config.download_signing_key_base64,
        account.account_id,
        &channel.version,
    )
    .map_err(|_| ApiError::unavailable("download_authorization_unavailable"))?;
    Ok(Json(ClientDownloadSessionResponse {
        version: channel.version,
        total_size: channel.total_size,
        manifest_url: channel.manifest_url,
        signature_url: channel.signature_url,
        files_base_url: channel.files_base_url,
        access_token,
        expires_at,
    }))
}

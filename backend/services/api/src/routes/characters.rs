use super::*;

pub async fn list_characters(
    State(state): State<AppState>,
    AuthAccount(account): AuthAccount,
) -> Result<Json<Vec<CharacterResponse>>, ApiError> {
    let characters = state
        .store
        .list_characters_by_account(account.account_id)
        .await?;
    Ok(Json(characters.iter().map(character_response).collect()))
}

pub async fn create_character(
    State(state): State<AppState>,
    AuthAccount(account): AuthAccount,
    Json(payload): Json<CreateCharacterRequest>,
) -> Result<(StatusCode, Json<CharacterResponse>), ApiError> {
    let name = payload.name.trim();
    CharacterRules::validate(name, &payload.archetype, &payload.gender)
        .map_err(ApiError::validation)?;
    let character = Character::new(
        Uuid::new_v4().to_string(),
        account.account_id,
        name,
        &payload.archetype,
        &payload.gender,
        now_rfc3339(),
    );
    match state.store.create_character(&character).await? {
        CharacterCreateOutcome::Created => {}
        CharacterCreateOutcome::SlotsFull => {
            return Err(ApiError::conflict("character_slots_full"));
        }
        CharacterCreateOutcome::NameUnavailable => {
            return Err(ApiError::conflict("character_name_unavailable"));
        }
    }
    let record = state
        .store
        .find_character_for_account(account.account_id, &character.character_id)
        .await?
        .ok_or_else(ApiError::internal)?;
    Ok((StatusCode::CREATED, Json(character_response(&record))))
}

pub async fn delete_character(
    State(state): State<AppState>,
    AuthAccount(account): AuthAccount,
    Path(character_id): Path<String>,
) -> Result<Json<CharacterResponse>, ApiError> {
    let scheduled_at = (Utc::now() + Duration::days(CharacterRules::DELETION_GRACE_DAYS))
        .to_rfc3339_opts(SecondsFormat::Secs, true);
    let record = state
        .store
        .schedule_character_deletion(account.account_id, &character_id, &scheduled_at)
        .await?
        .ok_or_else(|| ApiError::not_found("character_not_found"))?;
    Ok(Json(character_response(&record)))
}

pub async fn restore_character(
    State(state): State<AppState>,
    AuthAccount(account): AuthAccount,
    Path(character_id): Path<String>,
) -> Result<Json<CharacterResponse>, ApiError> {
    let record = state
        .store
        .restore_character(account.account_id, &character_id)
        .await?
        .ok_or_else(|| ApiError::not_found("character_not_found"))?;
    Ok(Json(character_response(&record)))
}

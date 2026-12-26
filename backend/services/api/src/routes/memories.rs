use super::*;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoryQuery {
    entity_id: Option<String>,
    limit: Option<i64>,
}

pub async fn admin_list_memories(
    State(state): State<AppState>,
    _admin: AdminAccount,
    Query(params): Query<MemoryQuery>,
) -> Result<Json<Vec<AiMemoryResponse>>, ApiError> {
    let memories = state
        .store
        .list_ai_memories(
            params
                .entity_id
                .as_deref()
                .filter(|value| !value.trim().is_empty()),
            params.limit.unwrap_or(50),
        )
        .await?;
    Ok(Json(memories.iter().map(memory_response).collect()))
}

pub async fn admin_create_memory(
    State(state): State<AppState>,
    _admin: AdminAccount,
    Json(payload): Json<CreateAiMemoryRequest>,
) -> Result<(StatusCode, Json<AiMemoryResponse>), ApiError> {
    let entity_id = payload.entity_id.trim();
    let content = payload.content.trim();
    if entity_id.is_empty() || entity_id.len() > 128 {
        return Err(ApiError::validation("invalid_entity_id"));
    }
    if content.is_empty() || content.len() > 4000 {
        return Err(ApiError::validation("invalid_memory_content"));
    }
    if !payload.importance.is_finite() || !(0.0..=1.0).contains(&payload.importance) {
        return Err(ApiError::validation("invalid_importance"));
    }
    if payload.tags.len() > 20 {
        return Err(ApiError::validation("too_many_tags"));
    }
    let tags = payload
        .tags
        .into_iter()
        .map(|tag| tag.trim().to_string())
        .filter(|tag| !tag.is_empty())
        .collect::<Vec<_>>();
    let memory = AiMemoryRecord {
        memory_id: Uuid::new_v4().to_string(),
        entity_id: entity_id.to_string(),
        content: content.to_string(),
        importance: payload.importance,
        tags,
        created_at: now_rfc3339(),
    };
    state.store.create_ai_memory(&memory).await?;
    Ok((StatusCode::CREATED, Json(memory_response(&memory))))
}

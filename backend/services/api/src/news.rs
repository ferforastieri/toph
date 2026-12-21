use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use chrono::{SecondsFormat, Utc};
use serde::Deserialize;
use toph_persistence::{AuditRecord, NewsRecord};
use toph_protocol::{NewsInput, NewsPage, NewsResponse};
use uuid::Uuid;

use crate::{auth::AdminAccount, error::ApiError, routes::new_numeric_id, state::AppState};

#[derive(Deserialize)]
pub struct NewsQuery {
    locale: String,
    page: Option<u32>,
}

fn validate_locale(locale: &str) -> Result<(), ApiError> {
    match locale {
        "pt" | "en" | "es" => Ok(()),
        _ => Err(ApiError::validation("invalid_locale")),
    }
}

pub async fn list(
    State(state): State<AppState>,
    Query(query): Query<NewsQuery>,
) -> Result<Json<NewsPage>, ApiError> {
    const SIZE: i64 = 3;
    validate_locale(&query.locale)?;
    let page = query.page.unwrap_or(1);
    if page == 0 {
        return Err(ApiError::validation("invalid_page"));
    }
    let mut records = state
        .store
        .list_news(query.locale, i64::from(page - 1) * SIZE, SIZE + 1)
        .await?;
    let has_more = records.len() > SIZE as usize;
    records.truncate(SIZE as usize);
    let items = records.into_iter().map(response).collect();
    Ok(Json(NewsPage { items, has_more }))
}

fn response(row: NewsRecord) -> NewsResponse {
    NewsResponse {
        id: row.news_id,
        published_at: row.published_at,
        article: NewsInput {
            title: row.title,
            body: row.body,
            category: row.category,
            locale: row.locale,
            scene: row.scene,
        },
    }
}

fn article(id: String, input: NewsInput) -> Result<NewsRecord, ApiError> {
    validate_locale(&input.locale)?;
    let text = |value: String, max: usize| {
        let value = value.trim();
        if value.is_empty() || value.chars().count() > max {
            return Err(ApiError::validation("invalid_news"));
        }
        Ok(value.to_owned())
    };
    if !matches!(
        input.scene.as_str(),
        "solmar" | "aurora" | "serena" | "corsaria"
    ) {
        return Err(ApiError::validation("invalid_scene"));
    }
    Ok(NewsRecord {
        news_id: id,
        published_at: Utc::now().to_rfc3339_opts(SecondsFormat::Micros, true),
        title: text(input.title, 140)?,
        category: text(input.category, 40)?,
        body: text(input.body, 4000)?,
        locale: input.locale,
        scene: input.scene,
    })
}

fn audit(admin: AdminAccount, action: &str, id: &str) -> AuditRecord {
    AuditRecord {
        audit_id: new_numeric_id(),
        administrator_account_id: admin.0.account_id,
        action: action.into(),
        target: id.to_owned(),
        details: String::new(),
        created_at: crate::now_rfc3339(),
    }
}

pub async fn publish(
    State(state): State<AppState>,
    admin: AdminAccount,
    Json(input): Json<NewsInput>,
) -> Result<(StatusCode, Json<NewsResponse>), ApiError> {
    let row = article(Uuid::new_v4().to_string(), input)?;
    let log = audit(admin, "news.publish", &row.news_id);
    state.store.publish_news(row.clone(), log).await?;
    Ok((StatusCode::CREATED, Json(response(row))))
}

pub async fn edit(
    State(state): State<AppState>,
    admin: AdminAccount,
    Path(id): Path<String>,
    Json(input): Json<NewsInput>,
) -> Result<StatusCode, ApiError> {
    let log = audit(admin, "news.edit", &id);
    let row = article(id.clone(), input)?;
    if !state.store.change_news(id, Some(row), log).await? {
        return Err(ApiError::not_found("news_not_found"));
    }
    Ok(StatusCode::NO_CONTENT)
}

pub async fn remove(
    State(state): State<AppState>,
    admin: AdminAccount,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let log = audit(admin, "news.remove", &id);
    if !state.store.change_news(id, None, log).await? {
        return Err(ApiError::not_found("news_not_found"));
    }
    Ok(StatusCode::NO_CONTENT)
}

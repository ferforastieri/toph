use crate::{
    auth::{AdminAccount, now_rfc3339},
    error::ApiError,
    routes::new_numeric_id,
    state::AppState,
};
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde_json::{Value, json};
use toph_domain::character::ARCHETYPES;
use toph_game_data::balance::{BalanceChange, Stats};
use toph_persistence::{AuditRecord, models::BalanceRecord};

pub async fn list(
    State(state): State<AppState>,
    _admin: AdminAccount,
) -> Result<Json<Value>, ApiError> {
    let records = state.store.balances().await?;
    let mut classes = serde_json::Map::new();
    for class in ARCHETYPES {
        let initial = Stats::initial(class);
        let record = records.iter().find(|r| r.archetype == *class);
        let stats = record
            .map(|r| serde_json::from_str::<Stats>(&r.payload))
            .transpose()
            .map_err(|_| ApiError::internal())?
            .unwrap_or(initial);
        classes.insert(
            class.to_string(),
            json!({"initial":initial,"stats":stats,"revision":record.map_or(0,|r|r.revision)}),
        );
    }
    Ok(Json(
        json!({"classes":classes,"min":Stats::MIN,"max":Stats::MAX}),
    ))
}

pub async fn update(
    State(state): State<AppState>,
    admin: AdminAccount,
    Path(class): Path<String>,
    Json(change): Json<BalanceChange>,
) -> Result<StatusCode, ApiError> {
    let reason = change.reason.trim();
    if !ARCHETYPES.contains(&class.as_str())
        || !(0..i64::MAX).contains(&change.revision)
        || !change.stats.valid()
        || !(3..=160).contains(&reason.chars().count())
    {
        return Err(ApiError::validation("invalid_balance"));
    }
    let records = state.store.balances().await?;
    let previous = records.iter().find(|r| r.archetype == class);
    if previous.map_or(0, |r| r.revision) != change.revision {
        return Err(ApiError::conflict("stale_balance"));
    }
    let before = previous
        .map(|r| serde_json::from_str::<Stats>(&r.payload))
        .transpose()
        .map_err(|_| ApiError::internal())?
        .unwrap_or_else(|| Stats::initial(&class));
    let revision = change.revision + 1;
    let audit = AuditRecord {
        audit_id: new_numeric_id(),
        administrator_account_id: admin.0.account_id,
        action: "balance.update".into(),
        target: class.clone(),
        created_at: now_rfc3339(),
        details: json!({"reason":reason,"revision":revision,"before":before,"after":change.stats})
            .to_string(),
    };
    let record = BalanceRecord {
        archetype: class,
        revision,
        payload: serde_json::to_string(&change.stats).map_err(|_| ApiError::internal())?,
    };
    if !state.store.save_balance(record, audit).await? {
        return Err(ApiError::conflict("stale_balance"));
    }
    Ok(StatusCode::NO_CONTENT)
}

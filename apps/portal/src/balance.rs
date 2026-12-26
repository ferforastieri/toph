use super::*;

pub(super) async fn action_admin_balance(
    State(state): State<AppState>,
    Path(class): Path<String>,
    headers: HeaderMap,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    if !same_origin_ok(&state, &headers) {
        return forbidden();
    }
    let (session, access, locale) = match require_admin(&state, &headers).await {
        Ok(value) => value,
        Err(response) => return response,
    };
    let class_id = class_id_for_any_slug(&class)
        .unwrap_or("warrior")
        .to_string();
    let Ok(revision) = form
        .get("revision")
        .and_then(|value| value.parse::<i64>().ok())
        .ok_or(())
    else {
        return admin_redirect(
            &state,
            &session,
            locale,
            &[
                ("balanceClass", class_id),
                ("erro", "invalid_request".into()),
            ],
            "#balance-editor",
        );
    };
    let reason = form
        .get("reason")
        .map(|value| value.trim().to_string())
        .unwrap_or_default();
    let mut stats = StatsMap::new();
    for &key in BALANCE_GROUPS.iter().flat_map(|(_, keys)| *keys) {
        let form_key = format!("stat_{key}");
        let Some(value) = form
            .get(&form_key)
            .and_then(|value| value.parse::<i64>().ok())
        else {
            return admin_redirect(
                &state,
                &session,
                locale,
                &[
                    ("balanceClass", class_id),
                    ("erro", "invalid_request".into()),
                ],
                "#balance-editor",
            );
        };
        stats.insert(key.to_string(), value);
    }
    match state
        .backend
        .admin_update_balance(&access, &class_id, revision, &stats, &reason)
        .await
    {
        Ok(()) => admin_redirect(
            &state,
            &session,
            locale,
            &[("balanceClass", class_id), ("ok", "balanceSaved".into())],
            "#balance-editor",
        ),
        Err(error) => admin_redirect(
            &state,
            &session,
            locale,
            &[("balanceClass", class_id), ("erro", error.code)],
            "#balance-editor",
        ),
    }
}

pub const BALANCE_GROUPS: [(&str, &[&str]); 4] = [
    (
        "resources",
        &[
            "maxHp",
            "maxMana",
            "hpRegen",
            "manaRegen",
            "manaCost",
            "growth",
        ],
    ),
    (
        "offense",
        &[
            "physicalAttack",
            "magicAttack",
            "accuracy",
            "crit",
            "critDamage",
            "intervalMs",
            "range",
        ],
    ),
    (
        "defense",
        &[
            "physicalDefense",
            "magicDefense",
            "evasion",
            "critEvasion",
            "critReduction",
        ],
    ),
    (
        "hunting",
        &[
            "damageBoost",
            "damageReduction",
            "skillBoost",
            "skillReduction",
            "monsterBoost",
            "monsterReduction",
            "xpBoost",
            "extraDrop",
        ],
    ),
];

#[cfg(test)]
mod tests {
    use super::BALANCE_GROUPS;
    use toph_game_data::{CLASS_IDS, balance::Stats};

    #[test]
    fn editor_covers_all_attributes_once_for_every_class() {
        let mut editor: Vec<_> = BALANCE_GROUPS
            .iter()
            .flat_map(|(_, keys)| keys.iter().copied())
            .collect();
        editor.sort_unstable();
        for class in CLASS_IDS {
            let stats = Stats::initial(class);
            assert!(stats.valid(), "{class}");
            let wire = serde_json::to_value(stats).unwrap();
            let mut keys: Vec<_> = wire
                .as_object()
                .unwrap()
                .keys()
                .map(String::as_str)
                .collect();
            keys.sort_unstable();
            assert_eq!(editor, keys, "{class}");
        }
    }
}

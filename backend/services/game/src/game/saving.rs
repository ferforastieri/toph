use super::*;

pub(super) fn cleanup_disconnected_players(
    mut commands: Commands,
    resources: Res<ServerResources>,
    timeline: Res<LocalTimeline>,
    players: Query<(
        Entity,
        &PlayerSession,
        &PlayerVitals,
        &PlayerProgress,
        &Position,
    )>,
    links: Query<(), (With<ClientOf>, With<Connected>)>,
    mut mobs: Query<&mut MobRuntime, With<MobHealth>>,
) {
    let tick = now_tick(&timeline);
    for (entity, session, vitals, private, position) in &players {
        if links.contains(session.client) {
            continue;
        }
        let progress = progress_from(vitals, private);
        let mut changes = HashMap::new();
        if session.last_saved.as_ref() != Some(&progress) {
            changes.insert(session.character_id.clone(), progress);
        }
        let _ = resources.persistence.send(PersistSnapshot {
            changes,
            confirmed: None,
            realm: session.realm.clone(),
            world_id: resources.config.world_id.clone(),
            tick,
            players: vec![PersistPlayer {
                character_id: session.character_id.clone(),
                x: position.x,
                z: position.z,
            }],
        });
        for mut mob in &mut mobs {
            if mob.target == Some(entity) {
                mob.target = None;
            }
        }
        commands.entity(entity).despawn();
    }
}

pub(super) fn persist_players(
    resources: Res<ServerResources>,
    timeline: Res<LocalTimeline>,
    mut players: Query<(
        &PlayerVitals,
        &PlayerProgress,
        &Position,
        &mut PlayerSession,
    )>,
) {
    let tick = now_tick(&timeline);
    let every = resources.config.persist_every_ticks.max(1);
    if !tick.is_multiple_of(every) {
        return;
    }
    let mut changes = HashMap::new();
    let mut by_realm: HashMap<String, Vec<PersistPlayer>> = HashMap::new();
    for (vitals, private, position, mut session) in &mut players {
        let progress = progress_from(vitals, private);
        if session.last_saved.as_ref() != Some(&progress) {
            session.last_saved = Some(progress.clone());
            changes.insert(session.character_id.clone(), progress);
        }
        by_realm
            .entry(session.realm.clone())
            .or_default()
            .push(PersistPlayer {
                character_id: session.character_id.clone(),
                x: position.x,
                z: position.z,
            });
    }
    if !changes.is_empty() {
        let _ = resources.persistence.send(PersistSnapshot {
            changes,
            confirmed: None,
            realm: String::new(),
            world_id: resources.config.world_id.clone(),
            tick,
            players: Vec::new(),
        });
    }
    for (realm, players) in by_realm {
        let _ = resources.persistence.send(PersistSnapshot {
            changes: HashMap::new(),
            confirmed: None,
            realm,
            world_id: resources.config.world_id.clone(),
            tick,
            players,
        });
    }
}

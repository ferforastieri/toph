use super::*;

pub(super) fn handle_new_links(
    mut commands: Commands,
    timeline: Res<LocalTimeline>,
    links: Query<Entity, (With<ClientOf>, Added<Connected>)>,
) {
    let tick = now_tick(&timeline);
    for entity in &links {
        commands.entity(entity).insert(LinkSession {
            connected_tick: tick,
            auth_pending: false,
            authenticated: false,
            rejected_tick: None,
        });
    }
}

pub(super) fn receive_auth_requests(
    players: Query<&PlayerSession>,
    saves: Res<Saves>,
    resources: Res<ServerResources>,
    mut links: Query<(Entity, &mut MessageReceiver<AuthRequest>, &mut LinkSession), With<ClientOf>>,
) {
    for (client, mut receiver, mut link) in &mut links {
        for request in receiver.receive() {
            if link.authenticated || link.auth_pending || link.rejected_tick.is_some() {
                continue;
            }
            link.auth_pending = true;
            let store = resources.store.clone();
            let config = resources.config.clone();
            let world = resources.world.clone();
            let auth_tx = resources.auth_tx.clone();
            // A read started before the last logout checkpoint must never replace it.
            let stale = saves.closing(&request.character_id)
                || players
                    .iter()
                    .any(|s| s.character_id == request.character_id);
            resources.runtime.spawn(async move {
                let result = load_character(&store, &config, &world, &request)
                    .await
                    .and_then(|loaded| {
                        if stale {
                            Err("already_playing".into())
                        } else {
                            Ok(loaded)
                        }
                    });
                let _ = auth_tx.send(AuthOutcome { client, result });
            });
            break;
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn process_auth_outcomes(
    mut commands: Commands,
    resources: Res<ServerResources>,
    inbox: Res<AuthInbox>,
    timeline: Res<LocalTimeline>,
    mut senders: Query<&mut MessageSender<AuthResult>, With<ClientOf>>,
    mut links: Query<(&mut LinkSession, &RemoteId), With<ClientOf>>,
    players: Query<&PlayerSession>,
    mut regions: ResMut<Regions>,
    mut allocator: ResMut<RoomAllocator>,
    saves: Res<Saves>,
) {
    let outcomes: Vec<AuthOutcome> = {
        let mut rx = inbox.0.lock().expect("auth inbox lock");
        let mut outcomes = Vec::new();
        while let Ok(outcome) = rx.try_recv() {
            outcomes.push(outcome);
        }
        outcomes
    };
    let tick = now_tick(&timeline);
    // Commands are deferred. Reserve new characters until Bevy applies spawns.
    let mut joining = std::collections::HashSet::new();
    for outcome in outcomes {
        let Ok((mut link, remote_id)) = links.get_mut(outcome.client) else {
            continue;
        };
        link.auth_pending = false;
        match outcome.result {
            Err(code) => {
                if let Ok(mut sender) = senders.get_mut(outcome.client) {
                    sender.send::<GameChannel>(AuthResult::Error { code });
                }
                link.rejected_tick = Some(tick);
            }
            Ok(loaded) => {
                if saves.closing(&loaded.character_id)
                    || players
                        .iter()
                        .any(|session| session.character_id == loaded.character_id)
                    || !joining.insert(loaded.character_id.clone())
                {
                    if let Ok(mut sender) = senders.get_mut(outcome.client) {
                        sender.send::<GameChannel>(AuthResult::Error {
                            code: "already_playing".into(),
                        });
                    }
                    link.rejected_tick = Some(tick);
                    continue;
                }
                let Some(grid) = regions.enter(
                    &loaded.realm,
                    &resources.world,
                    &mut allocator,
                    &mut commands,
                ) else {
                    if let Ok(mut sender) = senders.get_mut(outcome.client) {
                        sender.send::<GameChannel>(AuthResult::Error {
                            code: "server_unavailable".into(),
                        });
                    }
                    link.rejected_tick = Some(tick);
                    continue;
                };
                commands
                    .entity(outcome.client)
                    .insert((grid.view(loaded.position), ReplicationSender));
                let success = spawn_player(
                    &mut commands,
                    &resources,
                    &loaded,
                    grid,
                    outcome.client,
                    remote_id.0,
                    tick,
                );
                link.authenticated = true;
                if let Ok(mut sender) = senders.get_mut(outcome.client) {
                    sender.send::<GameChannel>(AuthResult::Ok(success));
                }
            }
        }
    }
}

pub(super) fn enforce_link_timeouts(
    mut commands: Commands,
    timeline: Res<LocalTimeline>,
    links: Query<(Entity, &LinkSession), With<ClientOf>>,
) {
    let tick = now_tick(&timeline);
    for (entity, link) in &links {
        let timed_out = (!link.authenticated
            && tick.saturating_sub(link.connected_tick) > AUTH_TIMEOUT_TICKS)
            || link
                .rejected_tick
                .is_some_and(|rejected| tick.saturating_sub(rejected) > REJECT_TIMEOUT_TICKS);
        if timed_out {
            commands.trigger(Disconnect { entity });
        }
    }
}

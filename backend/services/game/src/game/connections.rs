use super::*;
use std::collections::HashSet;

type ActiveClient = (With<ClientOf>, With<Connected>);

/// A concurrent read may finish after the winning session has already
/// disconnected and saved. Remember the admission even after logout.
#[derive(Default)]
pub(super) enum AuthRead {
    #[default]
    Idle,
    Loading(String),
    Superseded,
}

impl AuthRead {
    fn invalidate(&mut self, admitted: &HashSet<String>) {
        if let Self::Loading(id) = self
            && admitted.contains(id)
        {
            *self = Self::Superseded;
        }
    }

    fn finish(&mut self, id: &str) -> bool {
        matches!(std::mem::take(self), Self::Loading(requested) if requested == id)
    }
}

fn release_unclaimed(resources: &ServerResources, loaded: LoadedCharacter) {
    let store = resources.store.clone();
    resources.runtime.spawn(async move {
        let _ = store
            .release_character(&loaded.character_id, &loaded.lease)
            .await;
    });
}

pub(super) fn handle_new_links(
    mut commands: Commands,
    timeline: Res<LocalTimeline>,
    links: Query<Entity, (With<ClientOf>, Added<Connected>)>,
) {
    let tick = now_tick(&timeline);
    for entity in &links {
        commands.entity(entity).insert(LinkSession {
            connected_tick: tick,
            auth_read: AuthRead::Idle,
            authenticated: false,
            rejected_tick: None,
        });
    }
}

pub(super) fn receive_auth_requests(
    players: Query<&PlayerSession>,
    saves: Res<Saves>,
    resources: Res<ServerResources>,
    mut links: Query<(Entity, &mut MessageReceiver<AuthRequest>, &mut LinkSession), ActiveClient>,
) {
    for (client, mut receiver, mut link) in &mut links {
        for request in receiver.receive() {
            if link.authenticated
                || !matches!(link.auth_read, AuthRead::Idle)
                || link.rejected_tick.is_some()
            {
                continue;
            }
            let store = resources.store.clone();
            let config = resources.config.clone();
            let world = resources.world.clone();
            let auth_tx = resources.auth_tx.clone();
            // A read started before the last logout checkpoint must never replace it.
            let stale = saves.closing(&request.character_id)
                || players
                    .iter()
                    .any(|s| s.character_id == request.character_id);
            link.auth_read = if stale {
                AuthRead::Superseded
            } else {
                AuthRead::Loading(request.character_id.clone())
            };
            resources.runtime.spawn(async move {
                let result = load_character(&store, &config, &world, &request).await;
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
    mut links: Query<(&mut LinkSession, &RemoteId), ActiveClient>,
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
    let mut joining = HashSet::new();
    for outcome in outcomes {
        let Ok((mut link, remote_id)) = links.get_mut(outcome.client) else {
            if let Ok(loaded) = outcome.result {
                release_unclaimed(&resources, loaded);
            }
            continue;
        };
        match outcome.result {
            Err(code) => {
                if let Ok(mut sender) = senders.get_mut(outcome.client) {
                    sender.send::<GameChannel>(AuthResult::Error { code });
                }
                link.rejected_tick = Some(tick);
            }
            Ok(loaded) => {
                if !link.auth_read.finish(&loaded.character_id)
                    || loaded.leased_at.elapsed() >= Duration::from_secs(10)
                    || saves.closing(&loaded.character_id)
                    || players
                        .iter()
                        .any(|session| session.character_id == loaded.character_id)
                    || joining.contains(&loaded.character_id)
                {
                    if let Ok(mut sender) = senders.get_mut(outcome.client) {
                        sender.send::<GameChannel>(AuthResult::Error {
                            code: "already_playing".into(),
                        });
                    }
                    release_unclaimed(&resources, loaded);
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
                    release_unclaimed(&resources, loaded);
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
                joining.insert(loaded.character_id);
                link.authenticated = true;
                if let Ok(mut sender) = senders.get_mut(outcome.client) {
                    sender.send::<GameChannel>(AuthResult::Ok(success));
                }
            }
        }
    }
    if !joining.is_empty() {
        for (mut link, _) in &mut links {
            link.auth_read.invalidate(&joining);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn late_read_cannot_replace_a_newer_session_after_logout() {
        let mut delayed = AuthRead::Loading("alice".into());
        let mut other = AuthRead::Loading("bruno".into());
        let admitted = HashSet::from(["alice".into()]);
        delayed.invalidate(&admitted);
        other.invalidate(&admitted);
        // Neither an active player nor a pending save remains by now.
        delayed.invalidate(&HashSet::new());
        assert!(!delayed.finish("alice"));
        assert!(other.finish("bruno"));
        let mut fresh = AuthRead::Loading("alice".into());
        assert!(fresh.finish("alice"));
    }
}

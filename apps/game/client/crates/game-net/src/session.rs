use super::*;

pub(super) fn mark_connected(
    connected: Query<(), (With<Client>, Added<Connected>)>,
    mut senders: Query<&mut MessageSender<AuthRequest>, With<Client>>,
    boot: Res<Boot>,
    mut auth_sent: ResMut<AuthSent>,
    mut session: ResMut<SessionState>,
    mut stats: ResMut<NetStats>,
    play_seen: Res<PlaySeen>,
) {
    if connected.iter().next().is_none() {
        return;
    }
    stats.connected = true;
    stats.tick_hz = 0;
    if auth_sent.0 {
        return;
    }
    if let Ok(mut sender) = senders.single_mut() {
        sender.send::<GameChannel>(AuthRequest {
            ticket: boot.ticket.clone(),
            character_id: boot.character.id.clone(),
        });
        auth_sent.0 = true;
        if !play_seen.0 {
            session.phase = SessionPhase::Authenticating;
        }
    }
}

pub(super) fn receive_auth(
    mut receivers: Query<&mut MessageReceiver<AuthResult>, With<Client>>,
    mut session: ResMut<SessionState>,
    mut play_seen: ResMut<PlaySeen>,
) {
    for mut receiver in &mut receivers {
        for message in receiver.receive() {
            match message {
                AuthResult::Ok(success) => {
                    session.auth = Some(success);
                    session.phase = SessionPhase::Playing;
                    play_seen.0 = true;
                    hide_page_overlay();
                }
                AuthResult::Error { code } => {
                    if !play_seen.0 {
                        session.phase = SessionPhase::Error(code);
                    }
                    hide_page_overlay();
                }
            }
        }
    }
}

pub(super) fn receive_game_events(
    mut receivers: Query<&mut MessageReceiver<GameEvent>, With<Client>>,
    boot: Res<Boot>,
    mut session: ResMut<SessionState>,
    mut feed: ResMut<NoticeFeed>,
    mut stats: ResMut<NetStats>,
) {
    for mut receiver in &mut receivers {
        for event in receiver.receive() {
            match event {
                GameEvent::Town(view) => session.town = view,
                GameEvent::Party {
                    members,
                    invitation,
                } => {
                    if !invitation.is_empty() && session.invitation != invitation {
                        feed.push(
                            format!("Convite: {invitation} · Menu > Bolsa > Social"),
                            toph_game_core::NoticeTone::Info,
                        );
                    }
                    session.party = members;
                    session.invitation = invitation;
                }
                GameEvent::Timing { hz, peak_us } => {
                    stats.tick_hz = hz;
                    stats.peak_tick_us = peak_us;
                }
                GameEvent::Progress {
                    character_id,
                    progress,
                } => {
                    if character_id == boot.character.id {
                        session.progress = progress;
                    }
                }
                GameEvent::Notice { text, tone } => feed.push(text, tone),
            }
        }
    }
}

pub(super) fn detect_disconnect(
    disconnected: Query<(), (With<Client>, With<Disconnected>)>,
    mut session: ResMut<SessionState>,
    mut stats: ResMut<NetStats>,
) {
    if disconnected.iter().next().is_none() {
        return;
    }
    stats.connected = false;
    if matches!(
        session.phase,
        SessionPhase::Playing | SessionPhase::Authenticating
    ) {
        hide_page_overlay();
        session.phase = SessionPhase::Disconnected;
        session.auth = None;
        session.progress = default();
        session.town = default();
        session.party.clear();
        session.invitation.clear();
        session.request = None;
    }
}

pub(super) fn connection_timeout(
    time: Res<Time<Real>>,
    boot: Res<Boot>,
    mut session: ResMut<SessionState>,
    mut timer: Local<(SessionPhase, f32)>,
    mut attempted: Local<bool>,
) {
    if timer.0 != session.phase {
        *timer = (session.phase.clone(), 0.);
        *attempted = false;
    }
    timer.1 += time.delta_secs();
    if *attempted {
        return;
    }
    match session.phase {
        SessionPhase::Error(ref code) if code == "already_playing" && timer.1 >= 3. => {
            *attempted = true;
            bootstrap::retry_connection(&boot, false);
        }
        SessionPhase::Connecting | SessionPhase::Authenticating if timer.1 > 20. => {
            hide_page_overlay();
            session.phase = SessionPhase::Disconnected;
        }
        SessionPhase::Disconnected if timer.1 >= 3. => {
            *attempted = true;
            bootstrap::retry_connection(&boot, false);
        }
        SessionPhase::Playing if timer.1 >= 60. => {
            *attempted = true;
            bootstrap::retry_connection(&boot, true);
        }
        _ => {}
    }
}

pub(super) fn send_town_request(
    mut session: ResMut<SessionState>,
    mut clients: Query<&mut MessageSender<TownRequest>, With<Client>>,
) {
    if session.phase == SessionPhase::Playing
        && session.request.is_some()
        && let Ok(mut sender) = clients.single_mut()
        && let Some(command) = session.request.take()
    {
        sender.send::<GameChannel>(command);
    }
}

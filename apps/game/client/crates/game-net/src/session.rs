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
    stats.tick_hz = TICK_HZ;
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
) {
    for mut receiver in &mut receivers {
        for event in receiver.receive() {
            match event {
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
        session.phase = SessionPhase::Disconnected;
    }
}

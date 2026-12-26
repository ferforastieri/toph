use super::*;

pub(super) fn start_connection(
    mut commands: Commands,
    boot: Res<Boot>,
    mut session: ResMut<SessionState>,
    mut gate: ResMut<ConnectGate>,
) {
    gate.frames = gate.frames.saturating_add(1);
    // Let the first rendered frames compile shaders before opening the socket, so
    // the initial ping/RTT sample is not polluted by startup stalls.
    if gate.frames != 4 {
        return;
    }
    if !bootstrap::valid_transport(&boot) {
        session.phase = SessionPhase::Error("invalid_transport".into());
        hide_page_overlay();
        return;
    }
    let local_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), 0);
    let entity = commands
        .spawn((
            Client,
            RawClient,
            LocalAddr(local_addr),
            ReplicationSender,
            ReplicationReceiver,
            PingManager::new(PingConfig {
                ping_interval: Duration::from_millis(500),
            }),
            WebTransportClientIo {
                target: Some(boot.endpoint.clone()),
                certificate_digest: boot.certificate_digest.clone(),
            },
        ))
        .id();
    commands.trigger(Connect { entity });
}

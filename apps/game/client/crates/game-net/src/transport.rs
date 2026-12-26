use super::*;

pub(super) fn parse_ws_addr(url: &str) -> Option<SocketAddr> {
    let rest = url
        .strip_prefix("ws://")
        .or_else(|| url.strip_prefix("wss://"))?;
    let authority = rest.split('/').next()?;
    if let Ok(addr) = authority.parse::<SocketAddr>() {
        return Some(addr);
    }
    let host = authority.split(':').next()?;
    let port = if url.starts_with("wss://") { 443 } else { 80 };
    format!("{host}:{port}").parse().ok()
}

pub(super) fn start_connection(
    mut commands: Commands,
    boot: Res<Boot>,
    mut gate: ResMut<ConnectGate>,
) {
    gate.frames = gate.frames.saturating_add(1);
    // Let the first rendered frames compile shaders before opening the socket, so
    // the initial ping/RTT sample is not polluted by startup stalls.
    if gate.frames != 4 {
        return;
    }
    let server_addr =
        parse_ws_addr(&boot.endpoint).unwrap_or_else(|| SocketAddr::from(([0, 0, 0, 0], 0)));
    let local_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), 0);
    let entity = commands
        .spawn((
            Client,
            RawClient,
            LocalAddr(local_addr),
            PeerAddr(server_addr),
            ReplicationSender,
            ReplicationReceiver,
            PingManager::new(PingConfig {
                ping_interval: Duration::from_millis(500),
            }),
            WebSocketClientIo::from_url(ws_client_config(), boot.endpoint.clone()),
        ))
        .id();
    commands.trigger(Connect { entity });
}

pub(super) fn ws_client_config() -> ClientConfig {
    #[cfg(target_arch = "wasm32")]
    {
        ClientConfig
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        ClientConfig::builder().with_no_cert_validation()
    }
}

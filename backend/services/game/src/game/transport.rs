use super::*;

pub(super) fn start_server(mut commands: Commands, resources: Res<ServerResources>) {
    let ws_addr = resources
        .config
        .ws_bind_addr
        .parse::<std::net::SocketAddr>()
        .expect("validated ws bind address");
    let config = ServerConfig::builder()
        .with_bind_address(ws_addr)
        .with_no_encryption();
    let server = commands
        .spawn((RawServer, LocalAddr(ws_addr), WebSocketEndpoint { config }))
        .id();
    commands.trigger(Start { entity: server });
    tracing::info!(
        http = %resources.config.bind_addr,
        ws = %resources.config.ws_bind_addr,
        tick_hz = resources.config.tick_rate_hz,
        world = %resources.world.id,
        "toph-game server starting"
    );
}

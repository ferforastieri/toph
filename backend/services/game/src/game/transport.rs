use super::*;
use std::sync::atomic::Ordering;

pub(super) fn start_server(mut commands: Commands, resources: Res<ServerResources>) {
    let config = &resources.config;
    let server = commands
        .spawn((
            RawServer,
            LocalAddr(config.transport_addr),
            WebTransportEndpoint {
                certificate: config.identity.clone_identity(),
            },
        ))
        .id();
    commands.trigger(Start { entity: server });
    tracing::info!(http=%config.bind_addr, quic=%config.transport_addr, world=%resources.world.id,"starting game server");
}

pub(super) fn update_readiness(
    resources: Res<ServerResources>,
    endpoints: Query<(), (With<WebTransportEndpoint>, With<Linked>)>,
) {
    resources
        .config
        .ready
        .store(!endpoints.is_empty(), Ordering::Release);
}

use super::*;

pub(super) fn update_net_stats(
    time: Res<Time<Real>>,
    pings: Query<&PingManager, With<Client>>,
    mut stats: ResMut<NetStats>,
    mut window: Local<(f32, u32)>,
) {
    let dt = time.delta_secs();
    stats.frame_ms = dt * 1000.;
    if dt > 0.0 {
        window.0 += dt;
        window.1 += 1;
        if window.0 >= 0.5 {
            stats.fps = window.1 as f32 / window.0;
            window.0 = 0.0;
            window.1 = 0;
        }
    }
    if let Ok(ping) = pings.single() {
        stats.rtt_ms = ping.rtt().as_secs_f32() * 1000.0;
        stats.jitter_ms = ping.jitter().as_secs_f32() * 1000.0;
    }
}

use lightyear::transport::plugin::{PacketAcked, PacketLost, TransportSystems};
pub(super) fn register(app: &mut App) {
    app.add_observer(|_: On<PacketAcked>, mut stats: ResMut<NetStats>| stats.acked += 1)
        .add_observer(|_: On<PacketLost>, mut stats: ResMut<NetStats>| stats.lost += 1)
        .add_systems(
            PreUpdate,
            received
                .after(LinkSystems::Receive)
                .before(TransportSystems::Receive),
        )
        .add_systems(
            PostUpdate,
            sent.after(TransportSystems::Send).before(LinkSystems::Send),
        )
        .add_systems(FixedUpdate, count_replay);
}
fn received(links: Query<&Link, With<Client>>, mut stats: ResMut<NetStats>) {
    for link in &links {
        stats.received += link.recv.len() as u64;
    }
}
fn sent(links: Query<&Link, With<Client>>, mut stats: ResMut<NetStats>) {
    for link in &links {
        stats.sent += link.send.len() as u64;
    }
}
fn count_replay(manager: Res<PredictionManager>, mut stats: ResMut<NetStats>) {
    if manager.is_rollback() {
        stats.corrected_ticks += 1;
    }
}

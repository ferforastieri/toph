use super::*;

pub(super) fn update_net_stats(
    time: Res<Time<Real>>,
    pings: Query<&PingManager, With<Client>>,
    mut stats: ResMut<NetStats>,
    mut window: Local<(f32, u32)>,
) {
    let dt = time.delta_secs();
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

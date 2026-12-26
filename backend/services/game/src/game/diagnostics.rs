use super::*;
use std::time::Instant;

#[derive(Resource)]
pub(super) struct TickWindow {
    start: Instant,
    tick_start: Instant,
    ticks: u32,
    peak_us: u32,
}

impl Default for TickWindow {
    fn default() -> Self {
        let now = Instant::now();
        Self {
            start: now,
            tick_start: now,
            ticks: 0,
            peak_us: 0,
        }
    }
}

pub(super) fn begin_tick(mut window: ResMut<TickWindow>) {
    window.tick_start = Instant::now();
}

pub(super) fn finish_tick(
    mut window: ResMut<TickWindow>,
    players: Query<&PlayerSession>,
    saves: Res<Saves>,
    mut seconds: Local<u32>,
    mut senders: Query<&mut MessageSender<GameEvent>, With<ClientOf>>,
) {
    let now = Instant::now();
    let elapsed = now.duration_since(window.start);
    window.ticks += 1;
    window.peak_us = window.peak_us.max(
        now.duration_since(window.tick_start)
            .as_micros()
            .min(u32::MAX as u128) as u32,
    );
    if elapsed < Duration::from_secs(1) {
        return;
    }
    let hz = (f64::from(window.ticks) / elapsed.as_secs_f64()).round() as u32;
    *seconds += 1;
    if seconds.is_multiple_of(30) {
        tracing::info!(
            hz,
            peak_us = window.peak_us,
            players = players.iter().count(),
            checkpoints = saves.backlog(),
            "simulation"
        );
    }
    for session in &players {
        if let Ok(mut sender) = senders.get_mut(session.client) {
            sender.send::<GameChannel>(GameEvent::Timing {
                hz,
                peak_us: window.peak_us,
            });
        }
    }
    *window = TickWindow::default();
}

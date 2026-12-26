mod input;
use input::{PendingActions, latch_actions, read_input};
mod transport;
use transport::*;
mod session;
use session::*;
mod diagnostics;
use diagnostics::*;
mod prediction;
use prediction::*;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::time::Duration;

use bevy::prelude::*;
use lightyear::prelude::client::input::InputSystems;
use lightyear::prelude::client::*;
use lightyear::prelude::input::native::{ActionState, InputMarker};
use lightyear::prelude::*;
use lightyear::webtransport::client::WebTransportClientIo;
use toph_game_core::GameProtocolPlugin;
use toph_game_core::bootstrap::{Boot, hide_page_overlay};
use toph_game_core::*;

#[derive(Resource, Default)]
struct AuthSent(bool);

#[derive(Resource, Default)]
struct PlaySeen(bool);

#[derive(Resource, Default)]
struct ConnectGate {
    frames: u32,
}

pub struct GameNetPlugin;

impl Plugin for GameNetPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(ClientPlugins {
            tick_duration: Duration::from_secs_f64(1.0 / f64::from(TICK_HZ)),
        });
        app.add_plugins(GameProtocolPlugin);
        diagnostics::register(app);
        app.insert_resource(PredictionManager::default());
        app.insert_resource(AuthSent(false));
        app.insert_resource(PlaySeen(false));
        app.insert_resource(PendingActions::default());
        app.insert_resource(ConnectGate::default());
        app.add_systems(Startup, configure_input_delay);
        app.add_systems(
            Update,
            (
                start_connection,
                latch_actions,
                mark_connected,
                receive_auth,
                receive_game_events,
                send_town_request,
                detect_disconnect,
                connection_timeout,
                update_net_stats,
            )
                .chain(),
        );
        app.add_systems(
            FixedPreUpdate,
            buffer_input.in_set(InputSystems::WriteClientInputs),
        );
        app.add_systems(FixedUpdate, predict_movement);
        app.add_observer(handle_controlled_spawn);
    }
}

#[allow(clippy::type_complexity)]
fn buffer_input(
    session: Res<SessionState>,
    orbit: Res<CameraOrbit>,
    settings: Res<GameSettings>,
    keys: Res<ButtonInput<KeyCode>>,
    touch: Res<GameTouchInput>,
    mut pending: ResMut<PendingActions>,
    mut query: Query<
        (&mut ActionState<PlayerInput>, Option<&PlayerVitals>),
        With<InputMarker<PlayerInput>>,
    >,
) {
    let Ok((mut action, vitals)) = query.single_mut() else {
        return;
    };
    action.0 = if session.phase == SessionPhase::Playing
        && !settings.menu_open
        && !vitals.is_some_and(|v| !v.alive)
    {
        read_input(&keys, &touch, &orbit, &mut pending)
    } else {
        *pending = PendingActions::default();
        PlayerInput {
            mount: touch.mount,
            hostile: touch.hostile,
            ..default()
        }
    };
}

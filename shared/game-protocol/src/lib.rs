mod messages;
use bevy::prelude::*;
use lightyear::prelude::input::native::InputPlugin;
use lightyear::prelude::*;
pub use messages::*;
use toph_simulation::{
    LootInfo, MobHealth, MobInfo, NodeInfo, NodeReady, PlayerAction, PlayerIdentity, PlayerInput,
    PlayerVitals, Position,
};

/// Reliable ordered channel used for authentication and server events.
pub struct GameChannel;

/// Registers every message, channel, input and replicated component used by
/// the real-time protocol. Client and server must add this plugin after their
/// Lightyear plugin group so both sides register identical ids in the same
/// order.
pub struct GameProtocolPlugin;

impl Plugin for GameProtocolPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(InputPlugin::<PlayerInput>::default());
        app.add_channel::<GameChannel>(ChannelSettings {
            mode: ChannelMode::OrderedReliable(ReliableSettings::default()),
            ..default()
        })
        .add_direction(NetworkDirection::Bidirectional);

        app.register_message::<TownRequest>()
            .add_direction(NetworkDirection::ClientToServer);
        app.register_message::<AuthRequest>()
            .add_direction(NetworkDirection::ClientToServer);
        app.register_message::<AuthResult>()
            .add_direction(NetworkDirection::ServerToClient);
        app.register_message::<GameEvent>()
            .add_direction(NetworkDirection::ServerToClient);

        // Replicated simulation state.
        app.component::<PlayerIdentity>().replicate();
        app.component::<PlayerVitals>().replicate();
        app.component::<PlayerAction>().replicate();
        app.component::<Position>()
            .replicate()
            .predict()
            .add_linear_interpolation();
        app.component::<MobInfo>().replicate();
        app.component::<MobHealth>().replicate();
        app.component::<NodeInfo>().replicate();
        app.component::<NodeReady>().replicate();
        app.component::<LootInfo>().replicate();
    }
}

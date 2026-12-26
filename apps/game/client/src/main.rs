use std::sync::Arc;
use std::time::Duration;

use bevy::asset::AssetMetaCheck;
use bevy::prelude::*;
use toph_game_assets::GameAssetsPlugin;
use toph_game_audio::GameAudioPlugin;
use toph_game_character::GameCharacterPlugin;
use toph_game_core::bootstrap::load_boot;
use toph_game_core::{
    CameraOrbit, GameSettings, GameTouchInput, GameWorldMap, NetStats, NoticeFeed, SessionState,
    SfxQueue, WorldMap,
};
use toph_game_net::GameNetPlugin;
use toph_game_render::GameRenderPlugin;
use toph_game_ui::GameUiPlugin;
use toph_game_world::GameWorldPlugin;

fn main() {
    let Some(boot) = load_boot() else {
        eprintln!(
            "Toph: window.__TOPH_BOOT__ não encontrado. Abra o jogo pelo portal ou defina TOPH_BOOT_ENDPOINT e TOPH_BOOT_TICKET."
        );
        return;
    };
    let world = Arc::new(WorldMap::solmar());
    let mut app = App::new();
    app.insert_resource(ClearColor(Color::srgb(0.36, 0.58, 0.68)))
        .init_resource::<CameraOrbit>()
        .init_resource::<GameSettings>()
        .init_resource::<NetStats>()
        .init_resource::<NoticeFeed>()
        .init_resource::<SfxQueue>()
        .init_resource::<GameTouchInput>()
        .insert_resource(GameWorldMap(world))
        .insert_resource(SessionState {
            locale: boot.locale.clone(),
            server_name: boot.server_name.clone(),
            ..default()
        })
        .insert_resource(boot)
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Toph · Solmar".into(),
                        canvas: Some("#toph-game".into()),
                        fit_canvas_to_parent: true,
                        prevent_default_event_handling: false,
                        ..default()
                    }),
                    ..default()
                })
                .set(AssetPlugin {
                    meta_check: AssetMetaCheck::Never,
                    #[cfg(target_arch = "wasm32")]
                    file_path: "/game/assets".to_string(),
                    ..default()
                }),
        )
        .add_systems(PreStartup, allow_slow_frame_catch_up)
        .add_plugins((
            GameAssetsPlugin,
            GameNetPlugin,
            GameRenderPlugin,
            GameWorldPlugin,
            GameCharacterPlugin,
            GameUiPlugin,
            GameAudioPlugin,
        ));
    app.run();
}

/// Lets the fixed 60 Hz simulation catch up after long frames (software
/// renderers or throttled tabs) instead of losing wall-clock time and
/// drifting away from the server timeline.
fn allow_slow_frame_catch_up(mut virtual_time: ResMut<Time<Virtual>>) {
    virtual_time.set_max_delta(Duration::from_secs(2));
}

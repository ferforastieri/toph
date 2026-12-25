mod boot;
mod dom;
mod game;
mod net;

use bevy::{asset::AssetMetaCheck, prelude::*};
use game::GamePlugin;

fn main() {
    let Some(boot) = boot::load_boot() else {
        dom::show_error("Não foi possível carregar os dados da sessão.");
        return;
    };
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.34, 0.56, 0.67)))
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.72, 0.82, 0.95),
            brightness: 700.0,
            ..default()
        })
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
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
        .add_plugins(GamePlugin)
        .insert_resource(boot)
        .run();
}

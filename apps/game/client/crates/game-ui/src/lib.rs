mod components;
mod town;
use components::*;
mod map;
use map::*;
mod settings;
use settings::*;
mod mobile;
use mobile::*;
mod windows;
use windows::*;
mod overlay;
use overlay::*;
mod hud;
use hud::*;
use std::collections::{HashMap, HashSet};

use bevy::ecs::relationship::RelatedSpawnerCommands;
use bevy::ecs::system::EntityCommands;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::{Activate, Button};
use bevy::window::PrimaryWindow;
use toph_game_assets::FontAssets;
use toph_game_core::bootstrap::{Boot, navigate_to, reload_page};
use toph_game_core::theme;
use toph_game_core::{
    CameraOrbit, Controlled, GameSettings, GameTouchInput, GameWorldMap, MobInfo, NodeInfo,
    NoticeFeed, NoticeTone, PlayerIdentity, PlayerVitals, Position, Quality, SessionPhase,
    SessionState, Sfx, SfxQueue,
};

type Spawner<'a> = RelatedSpawnerCommands<'a, ChildOf>;

const MAP_EXTENT: f32 = 46.0;

#[derive(Component, Clone, Copy)]
struct ButtonStyle {
    base: Color,
    hover: Color,
    pressed: Color,
    border: Color,
}

#[derive(Component)]
struct OverlayRoot;

#[derive(Component)]
struct PlayerPanel;

#[derive(Component)]
struct CompactMap;

#[derive(Component)]
struct OverlayTitle;

#[derive(Component)]
struct OverlayDetail;

#[derive(Component)]
struct OverlayButtons;

#[derive(Component)]
struct MenuRoot;

#[derive(Component)]
struct MapRoot;

#[derive(Component)]
struct TouchOnly;

#[derive(Component)]
struct DesktopOnly;

#[derive(Component, Clone, Copy)]
enum HudField {
    Name,
    Level,
    HpValue,
    ManaValue,
    XpValue,
    Crystals,
    Potions,
    World,
    Status,
    Coordinates,
}

#[derive(Component, Clone, Copy)]
enum BarFill {
    Hp,
    Mana,
    Xp,
}

#[derive(Component)]
struct NoticeLine(usize);

#[derive(Component, Clone, Copy)]
enum SettingsValue {
    Master,
    Music,
    Sfx,
    Quality,
}

#[derive(Component, Clone, Copy)]
enum AdjustSetting {
    Master(f32),
    Music(f32),
    Sfx(f32),
    Quality,
}

#[derive(Component, Clone, Copy)]
enum DpadButton {
    Up,
    Down,
    Forward,
    Back,
    Left,
    Right,
    Sprint,
}

#[derive(Component, Clone, Copy)]
enum CameraControl {
    RotateLeft,
    RotateRight,
    ZoomIn,
    ZoomOut,
}

#[derive(Component)]
struct MapDot {
    actor: Entity,
    view: u8,
}

#[derive(Resource)]
struct MapViews {
    containers: [Entity; 2],
    actors: HashMap<(u8, Entity), Entity>,
}

pub struct GameUiPlugin;

impl Plugin for GameUiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<town::Panel>()
            .add_systems(Update, town::refresh)
            .add_systems(Startup, setup_ui)
            .add_systems(
                Update,
                (
                    apply_ui_font,
                    style_buttons,
                    apply_shortcuts,
                    touch_controls,
                    update_hud,
                    update_notices,
                    update_settings_values,
                    update_overlay,
                    sync_windows,
                    sync_minimap_actors,
                    update_map_dots,
                    adapt_viewport,
                ),
            );
    }
}

fn setup_ui(mut commands: Commands, boot: Res<Boot>, world: Res<GameWorldMap>) {
    let mut compact_map = Entity::PLACEHOLDER;
    let mut full_map = Entity::PLACEHOLDER;

    commands
        .spawn((
            Node {
                width: percent(100.0),
                height: percent(100.0),
                position_type: PositionType::Absolute,
                left: px(0.0),
                top: px(0.0),
                ..default()
            },
            Visibility::default(),
        ))
        .with_children(|root| {
            player_frame(root);
            world_status(root);
            compact_map = minimap(root, &world);
            notices(root);
            action_bar(root);
            touch_buttons(root);
            settings_window(root);
            town::window(root);
            full_map = map_window(root, &world);
            connection_overlay(root, &boot);
        });

    commands.insert_resource(MapViews {
        containers: [compact_map, full_map],
        actors: HashMap::new(),
    });
}

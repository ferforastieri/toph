use std::collections::{HashMap, HashSet};

use bevy::ecs::relationship::RelatedSpawnerCommands;
use bevy::ecs::system::EntityCommands;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::{Activate, Button};
use bevy::window::PrimaryWindow;
use toph_game_assets::{Boot, FontAssets, navigate_to, reload_page};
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
        app.add_systems(Startup, setup_ui).add_systems(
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

fn ui_button<'a>(
    parent: &'a mut Spawner<'_>,
    label: &str,
    width: f32,
    height: f32,
    primary: bool,
) -> EntityCommands<'a> {
    let (base, border) = if primary {
        (theme::JADE_DARK, theme::GOLD)
    } else {
        (theme::PANEL_LIGHT, theme::JADE_DARK)
    };
    let font_size = if width < 110.0 { 13.0 } else { 15.0 };
    let style = ButtonStyle {
        base,
        hover: theme::JADE_DARK.mix(&theme::JADE, 0.35),
        pressed: theme::JADE,
        border,
    };
    parent.spawn((
        Button,
        Hovered::default(),
        style,
        Node {
            width: px(width),
            height: px(height),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(px(1.0)),
            border_radius: BorderRadius::all(px(10.0)),
            ..default()
        },
        BackgroundColor(style.base),
        BorderColor::all(border),
        children![(
            Text::new(label),
            TextFont {
                font_size: FontSize::Px(font_size),
                ..default()
            },
            TextColor(theme::PARCHMENT),
        )],
    ))
}

fn label(text: &str, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(text),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
    )
}

fn panel_node(width: f32) -> Node {
    Node {
        width: px(width),
        flex_direction: FlexDirection::Column,
        padding: UiRect::all(px(14.0)),
        row_gap: px(8.0),
        border: UiRect::all(px(1.0)),
        border_radius: BorderRadius::all(px(14.0)),
        ..default()
    }
}

fn map_percent(x: f32, z: f32) -> (f32, f32) {
    let left = ((x.clamp(-MAP_EXTENT, MAP_EXTENT) + MAP_EXTENT) / (MAP_EXTENT * 2.0)) * 100.0;
    let top = ((z.clamp(-MAP_EXTENT, MAP_EXTENT) + MAP_EXTENT) / (MAP_EXTENT * 2.0)) * 100.0;
    (left, top)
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
            // ----- Top-left: character frame -----
            let mut player_panel = panel_node(320.0);
            player_panel.position_type = PositionType::Absolute;
            player_panel.left = px(18.0);
            player_panel.top = px(18.0);
            root.spawn((
                player_panel,
                PlayerPanel,
                BackgroundColor(theme::PANEL),
                BorderColor::all(theme::JADE_DARK),
            ))
            .with_children(|panel| {
                panel
                    .spawn(Node {
                        align_items: AlignItems::Center,
                        column_gap: px(12.0),
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn((
                            Node {
                                width: px(46.0),
                                height: px(46.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: UiRect::all(px(1.0)),
                                border_radius: BorderRadius::all(px(23.0)),
                                ..default()
                            },
                            BackgroundColor(theme::JADE_DARK),
                            BorderColor::all(theme::GOLD),
                            children![label("G", 22.0, theme::GOLD)],
                        ));
                        row.spawn(Node {
                            flex_direction: FlexDirection::Column,
                            row_gap: px(2.0),
                            ..default()
                        })
                        .with_children(|col| {
                            col.spawn((HudField::Name, label("—", 20.0, theme::PARCHMENT)));
                            col.spawn((HudField::Level, label("—", 15.0, Color::srgb(0.82, 0.90, 0.86))));
                        });
                    });

                panel.spawn((
                    HudField::HpValue,
                    label("PV 0 / 0", 13.0, theme::PARCHMENT),
                ));
                panel
                    .spawn((
                        Node {
                            width: percent(100.0),
                            height: px(12.0),
                            border_radius: BorderRadius::all(px(6.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.14, 0.08, 0.08)),
                    ))
                    .with_children(|bar| {
                        bar.spawn((
                            BarFill::Hp,
                            Node {
                                width: percent(100.0),
                                height: percent(100.0),
                                border_radius: BorderRadius::all(px(6.0)),
                                ..default()
                            },
                            BackgroundColor(theme::HP),
                        ));
                    });
                panel.spawn((
                    HudField::ManaValue,
                    label("PM 0 / 0", 13.0, theme::PARCHMENT),
                ));
                panel
                    .spawn((
                        Node {
                            width: percent(100.0),
                            height: px(10.0),
                            border_radius: BorderRadius::all(px(5.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.07, 0.09, 0.16)),
                    ))
                    .with_children(|bar| {
                        bar.spawn((
                            BarFill::Mana,
                            Node {
                                width: percent(100.0),
                                height: percent(100.0),
                                border_radius: BorderRadius::all(px(5.0)),
                                ..default()
                            },
                            BackgroundColor(theme::MANA),
                        ));
                    });
                panel.spawn((
                    HudField::XpValue,
                    label("XP 0 / 100", 13.0, theme::PARCHMENT),
                ));
                panel
                    .spawn((
                        Node {
                            width: percent(100.0),
                            height: px(8.0),
                            border_radius: BorderRadius::all(px(4.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.14, 0.11, 0.05)),
                    ))
                    .with_children(|bar| {
                        bar.spawn((
                            BarFill::Xp,
                            Node {
                                width: percent(0.0),
                                height: percent(100.0),
                                border_radius: BorderRadius::all(px(4.0)),
                                ..default()
                            },
                            BackgroundColor(theme::XP),
                        ));
                    });
                panel
                    .spawn(Node {
                        column_gap: px(18.0),
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn((HudField::Crystals, label("Cristais 0", 14.0, theme::GOLD)));
                        row.spawn((HudField::Potions, label("Poções 0", 14.0, theme::JADE)));
                    });
            });

            // ----- Top-center: world and connection status -----
            root.spawn((
                DesktopOnly,
                Node {
                    position_type: PositionType::Absolute,
                    top: px(18.0),
                    left: percent(50.0),
                    margin: UiRect::left(px(-170.0)),
                    width: px(340.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(4.0),
                    padding: UiRect::all(px(10.0)),
                    border: UiRect::all(px(1.0)),
                    border_radius: BorderRadius::all(px(12.0)),
                    ..default()
                },
                BackgroundColor(theme::PANEL),
                BorderColor::all(theme::JADE_DARK),
            ))
            .with_children(|top| {
                top.spawn((
                    HudField::World,
                    label("Solmar · Toph Alpha", 17.0, theme::GOLD),
                ));
                top.spawn((HudField::Status, label("60 Hz · -- ms · 60 FPS", 13.0, theme::JADE)));
                top.spawn((HudField::Coordinates, label("", 12.0, theme::MUTED)));
            });

            // ----- Top-right: minimap and menu buttons -----
            root.spawn(Node {
                position_type: PositionType::Absolute,
                right: px(18.0),
                top: px(18.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexEnd,
                row_gap: px(8.0),
                ..default()
            })
            .with_children(|right| {
                right
                    .spawn((
                        CompactMap,
                        panel_node(198.0),
                        BackgroundColor(theme::PANEL),
                        BorderColor::all(theme::JADE_DARK),
                    ))
                    .with_children(|panel| {
                        panel.spawn(label("MAPA DE SOLMAR", 12.0, theme::MUTED));
                        compact_map = spawn_map_view(panel, &world.0, 168.0, 0);
                    });
                right
                    .spawn(Node {
                        column_gap: px(8.0),
                        ..default()
                    })
                    .with_children(|row| {
                        ui_button(row, "MAPA", 88.0, 38.0, false)
                            .observe(on_toggle_map);
                        ui_button(row, "MENU", 88.0, 38.0, false)
                            .observe(on_open_menu);
                    });
            });

            // ----- Bottom-left: notices and desktop hints -----
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(18.0),
                    bottom: px(88.0),
                    width: px(540.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(4.0),
                    ..default()
                },
            ))
            .with_children(|left| {
                for i in 0..4 {
                    left.spawn((
                        NoticeLine(i),
                        Text::new(""),
                        TextFont {
                            font_size: FontSize::Px(15.0),
                            ..default()
                        },
                        TextColor(theme::PARCHMENT),
                    ));
                }
                left.spawn((
                    DesktopOnly,
                    label(
                        "WASD mover · Shift correr · Espaço atacar · F habilidade · E coletar · R poção · Q/E câmera · V 1ª pessoa · M mapa · Esc menu",
                        13.0,
                        Color::srgb(0.86, 0.92, 0.89),
                    ),
                ));
            });

            // ----- Bottom-center: desktop action bar -----
            root.spawn((
                DesktopOnly,
                Node {
                    position_type: PositionType::Absolute,
                    bottom: px(20.0),
                    left: percent(50.0),
                    margin: UiRect::left(px(-345.0)),
                    column_gap: px(8.0),
                    ..default()
                },
            ))
            .with_children(|bar| {
                ui_button(bar, "ATACAR · Espaço", 168.0, 50.0, true).observe(on_attack);
                ui_button(bar, "HABILIDADE · F", 168.0, 50.0, false).observe(on_skill);
                ui_button(bar, "COLETAR · E", 168.0, 50.0, false).observe(on_interact);
                ui_button(bar, "POÇÃO · R", 168.0, 50.0, false).observe(on_drink);
            });

            // ----- Touch controls: D-pad bottom-left -----
            root.spawn((
                TouchOnly,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(10.0),
                    bottom: px(12.0),
                    width: px(156.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(6.0),
                    ..default()
                },
                Visibility::Hidden,
            ))
            .with_children(|pad| {
                ui_button(pad, "^", 48.0, 48.0, false).insert(DpadButton::Forward).observe(on_touch_click);
                pad.spawn(Node {
                    column_gap: px(6.0),
                    ..default()
                })
                .with_children(|row| {
                    ui_button(row, "<", 48.0, 48.0, false).insert(DpadButton::Left).observe(on_touch_click);
                    ui_button(row, "v", 48.0, 48.0, false).insert(DpadButton::Back).observe(on_touch_click);
                    ui_button(row, ">", 48.0, 48.0, false).insert(DpadButton::Right).observe(on_touch_click);
                });
                ui_button(pad, "CORRER", 104.0, 34.0, false).insert(DpadButton::Sprint).observe(on_touch_click);
            });

            // ----- Touch actions and camera buttons bottom-right -----
            root.spawn((
                TouchOnly,
                Node {
                    position_type: PositionType::Absolute,
                    right: px(10.0),
                    bottom: px(12.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::FlexEnd,
                    row_gap: px(6.0),
                    ..default()
                },
                Visibility::Hidden,
            ))
            .with_children(|touch| {
                touch
                    .spawn(Node {
                        column_gap: px(6.0),
                        ..default()
                    })
                    .with_children(|row| {
                        ui_button(row, "<", 36.0, 36.0, false).insert(CameraControl::RotateLeft).observe(on_touch_click);
                        ui_button(row, ">", 36.0, 36.0, false).insert(CameraControl::RotateRight).observe(on_touch_click);
                        ui_button(row, "-", 36.0, 36.0, false).insert(CameraControl::ZoomIn).observe(on_touch_click);
                        ui_button(row, "+", 36.0, 36.0, false).insert(CameraControl::ZoomOut).observe(on_touch_click);
                    });
                touch
                    .spawn(Node {
                        column_gap: px(6.0),
                        ..default()
                    })
                    .with_children(|row| {
                        ui_button(row, "ATACAR", 86.0, 56.0, true)
                            .observe(on_attack);
                        ui_button(row, "HABILIDADE", 96.0, 56.0, false)
                            .observe(on_skill);
                    });
                touch
                    .spawn(Node {
                        column_gap: px(6.0),
                        ..default()
                    })
                    .with_children(|row| {
                        ui_button(row, "COLETAR", 96.0, 54.0, false)
                            .observe(on_interact);
                        ui_button(row, "POÇÃO", 86.0, 54.0, false)
                            .observe(on_drink);
                    });
            });

            // ----- Menu / settings overlay -----
            root.spawn((
                MenuRoot,
                Node {
                    width: percent(100.0),
                    height: percent(100.0),
                    position_type: PositionType::Absolute,
                    left: px(0.0),
                    top: px(0.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.01, 0.04, 0.04, 0.72)),
                Visibility::Hidden,
            ))
            .with_children(|overlay| {
                overlay
                    .spawn((
                        Node {
                            width: percent(92.0),
                            max_width: px(560.0),
                            flex_direction: FlexDirection::Column,
                            row_gap: px(12.0),
                            padding: UiRect::all(px(20.0)),
                            border: UiRect::all(px(1.0)),
                            border_radius: BorderRadius::all(px(18.0)),
                            ..default()
                        },
                        BackgroundColor(theme::PANEL),
                        BorderColor::all(theme::GOLD),
                    ))
                    .with_children(|card| {
                        card.spawn(label("Menu e configurações", 28.0, theme::GOLD));
                        settings_row(card, "Volume geral", SettingsValue::Master, AdjustSetting::Master(0.1));
                        settings_row(card, "Música", SettingsValue::Music, AdjustSetting::Music(0.1));
                        settings_row(card, "Efeitos", SettingsValue::Sfx, AdjustSetting::Sfx(0.1));
                        card.spawn(Node {
                            align_items: AlignItems::Center,
                            column_gap: px(8.0),
                            row_gap: px(8.0),
                            flex_wrap: FlexWrap::Wrap,
                            ..default()
                        })
                        .with_children(|row| {
                            row.spawn((
                                Node { width: px(140.0), ..default() },
                                children![label("Qualidade gráfica", 15.0, theme::PARCHMENT)],
                            ));
                            row.spawn((SettingsValue::Quality, label("Média", 15.0, theme::GOLD)));
                            ui_button(row, "ALTERNAR", 110.0, 34.0, false)
                                .observe(on_adjust_setting)
                                .insert(AdjustSetting::Quality);
                        });
                        card.spawn((
                            Node {
                                max_width: percent(100.0),
                                ..default()
                            },
                            label(
                                "Controles: WASD mover · Shift correr · Espaço atacar · F habilidade · E coletar · R poção · Q/E câmera · V 1ª pessoa · M mapa · Esc menu",
                                13.0,
                                theme::MUTED,
                            ),
                        ));
                        card.spawn(Node {
                            column_gap: px(8.0),
                            row_gap: px(8.0),
                            flex_wrap: FlexWrap::Wrap,
                            ..default()
                        })
                        .with_children(|row| {
                            ui_button(row, "FECHAR", 120.0, 42.0, true)
                                .observe(on_close_menu);
                            ui_button(row, "SAIR PARA A CONTA", 200.0, 42.0, false)
                                .observe(on_exit);
                        });
                    });
            });

            // ----- Full map overlay -----
            root.spawn((
                MapRoot,
                Node {
                    width: percent(100.0),
                    height: percent(100.0),
                    position_type: PositionType::Absolute,
                    left: px(0.0),
                    top: px(0.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    flex_direction: FlexDirection::Column,
                    row_gap: px(12.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.01, 0.04, 0.04, 0.78)),
                Visibility::Hidden,
            ))
            .with_children(|overlay| {
                overlay
                    .spawn((
                        Node {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: px(12.0),
                            padding: UiRect::all(px(20.0)),
                            border: UiRect::all(px(1.0)),
                            border_radius: BorderRadius::all(px(18.0)),
                            ..default()
                        },
                        BackgroundColor(theme::PANEL),
                        BorderColor::all(theme::GOLD),
                    ))
                    .with_children(|card| {
                        card.spawn(label("Mapa de Solmar", 26.0, theme::GOLD));
                        full_map = spawn_map_view(card, &world.0, 340.0, 1);
                        card.spawn((
                            Node {
                                max_width: px(340.0),
                                ..default()
                            },
                            label(
                                "Você dourado · outros jade · criaturas vermelho · nós ciano/rosa",
                                12.0,
                                theme::MUTED,
                            ),
                        ));
                        ui_button(card, "FECHAR MAPA", 170.0, 40.0, true)
                            .observe(on_close_map);
                    });
            });

            // ----- Connecting / error overlay -----
            root.spawn((
                OverlayRoot,
                Node {
                    width: percent(100.0),
                    height: percent(100.0),
                    position_type: PositionType::Absolute,
                    left: px(0.0),
                    top: px(0.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.015, 0.05, 0.05, 0.86)),
            ))
            .with_children(|overlay| {
                overlay
                    .spawn((
                        Node {
                            width: percent(92.0),
                            max_width: px(500.0),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: px(14.0),
                            padding: UiRect::all(px(24.0)),
                            border: UiRect::all(px(1.0)),
                            border_radius: BorderRadius::all(px(18.0)),
                            ..default()
                        },
                        BackgroundColor(theme::PANEL),
                        BorderColor::all(theme::GOLD),
                    ))
                    .with_children(|card| {
                        card.spawn((OverlayTitle, label("Toph", 34.0, theme::GOLD)));
                        card.spawn((
                            OverlayDetail,
                            Text::new("Conectando a Solmar..."),
                            TextFont {
                                font_size: FontSize::Px(17.0),
                                ..default()
                            },
                            TextColor(theme::PARCHMENT),
                        ));
                        card.spawn((
                            OverlayButtons,
                            Node {
                                column_gap: px(8.0),
                                row_gap: px(8.0),
                                flex_wrap: FlexWrap::Wrap,
                                justify_content: JustifyContent::Center,
                                ..default()
                            },
                            Visibility::Hidden,
                        ))
                        .with_children(|row| {
                            ui_button(row, "TENTAR NOVAMENTE", 190.0, 44.0, true)
                                .observe(on_retry);
                            ui_button(row, "VOLTAR À CONTA", 180.0, 44.0, false)
                                .observe(on_exit);
                        });
                        card.spawn(label(&boot.server_name, 12.0, theme::MUTED));
                    });
            });
        });

    commands.insert_resource(MapViews {
        containers: [compact_map, full_map],
        actors: HashMap::new(),
    });
    let _ = boot.server_name.len();
}

fn settings_row(
    parent: &mut Spawner<'_>,
    title: &str,
    value_marker: SettingsValue,
    adjust: AdjustSetting,
) {
    parent
        .spawn(Node {
            align_items: AlignItems::Center,
            column_gap: px(8.0),
            row_gap: px(8.0),
            flex_wrap: FlexWrap::Wrap,
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                Node {
                    width: px(140.0),
                    ..default()
                },
                children![label(title, 15.0, theme::PARCHMENT)],
            ));
            row.spawn((value_marker, label("0%", 15.0, theme::GOLD)));
            let minus = match adjust {
                AdjustSetting::Master(d) => AdjustSetting::Master(-d),
                AdjustSetting::Music(d) => AdjustSetting::Music(-d),
                AdjustSetting::Sfx(d) => AdjustSetting::Sfx(-d),
                AdjustSetting::Quality => AdjustSetting::Quality,
            };
            ui_button(row, "-", 36.0, 32.0, false)
                .observe(on_adjust_setting)
                .insert(minus);
            ui_button(row, "+", 36.0, 32.0, false)
                .observe(on_adjust_setting)
                .insert(adjust);
        });
}

fn spawn_map_view(
    parent: &mut Spawner<'_>,
    world: &toph_game_core::WorldMap,
    size: f32,
    id: u8,
) -> Entity {
    let mut container = Entity::PLACEHOLDER;
    parent
        .spawn((
            Node {
                width: px(size),
                height: px(size),
                position_type: PositionType::Relative,
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::all(px(12.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgb(0.05, 0.24, 0.28)),
            BorderColor::all(theme::JADE_DARK),
        ))
        .with_children(|map| {
            container = map.target_entity();
            map.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(7.6),
                    top: percent(7.6),
                    width: percent(84.8),
                    height: percent(84.8),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.13, 0.34, 0.23)),
            ));
            for prop in &world.props {
                let (left, top) = map_percent(prop.x, prop.z);
                let color = match prop.kind.as_str() {
                    "tree" | "bush" => Color::srgb(0.16, 0.5, 0.28),
                    "rock" => Color::srgb(0.55, 0.58, 0.57),
                    "lantern" => theme::GOLD,
                    "gate" | "well" | "stall" | "pillar" => Color::srgb(0.78, 0.68, 0.5),
                    _ => theme::JADE_DARK,
                };
                let dot = if size > 300.0 { 5.0 } else { 2.5 };
                map.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: percent(left),
                        top: percent(top),
                        width: px(dot),
                        height: px(dot),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(color),
                ));
            }
        });
    let _ = id;
    container
}

fn on_attack(_: On<Activate>, mut touch: ResMut<GameTouchInput>, mut queue: ResMut<SfxQueue>) {
    touch.attack_pressed = true;
    queue.push(Sfx::Click);
}

fn on_skill(_: On<Activate>, mut touch: ResMut<GameTouchInput>, mut queue: ResMut<SfxQueue>) {
    touch.skill_pressed = true;
    queue.push(Sfx::Click);
}

fn on_interact(_: On<Activate>, mut touch: ResMut<GameTouchInput>, mut queue: ResMut<SfxQueue>) {
    touch.interact_pressed = true;
    queue.push(Sfx::Click);
}

fn on_drink(_: On<Activate>, mut touch: ResMut<GameTouchInput>, mut queue: ResMut<SfxQueue>) {
    touch.drink_pressed = true;
    queue.push(Sfx::Click);
}

fn on_touch_click(_: On<Activate>, mut queue: ResMut<SfxQueue>) {
    queue.push(Sfx::Click);
}

fn on_open_menu(_: On<Activate>, mut settings: ResMut<GameSettings>, mut queue: ResMut<SfxQueue>) {
    settings.menu_open = true;
    queue.push(Sfx::Click);
}

fn on_close_menu(_: On<Activate>, mut settings: ResMut<GameSettings>, mut queue: ResMut<SfxQueue>) {
    settings.menu_open = false;
    queue.push(Sfx::Click);
}

fn on_toggle_map(_: On<Activate>, mut settings: ResMut<GameSettings>, mut queue: ResMut<SfxQueue>) {
    settings.map_open = !settings.map_open;
    queue.push(Sfx::Click);
}

fn on_close_map(_: On<Activate>, mut settings: ResMut<GameSettings>, mut queue: ResMut<SfxQueue>) {
    settings.map_open = false;
    queue.push(Sfx::Click);
}

fn on_retry(_: On<Activate>, mut queue: ResMut<SfxQueue>) {
    queue.push(Sfx::Click);
    reload_page();
}

fn on_exit(_: On<Activate>, boot: Res<Boot>, mut queue: ResMut<SfxQueue>) {
    queue.push(Sfx::Click);
    navigate_to(&boot.exit_url);
}

fn on_adjust_setting(
    activate: On<Activate>,
    buttons: Query<&AdjustSetting>,
    mut settings: ResMut<GameSettings>,
    mut queue: ResMut<SfxQueue>,
) {
    queue.push(Sfx::Click);
    let Ok(adjust) = buttons.get(activate.entity) else {
        return;
    };
    match adjust {
        AdjustSetting::Master(delta) => {
            settings.master_volume = (settings.master_volume + delta).clamp(0.0, 1.0);
        }
        AdjustSetting::Music(delta) => {
            settings.music_volume = (settings.music_volume + delta).clamp(0.0, 1.0);
        }
        AdjustSetting::Sfx(delta) => {
            settings.sfx_volume = (settings.sfx_volume + delta).clamp(0.0, 1.0);
        }
        AdjustSetting::Quality => {
            settings.quality = match settings.quality {
                Quality::Low => Quality::Medium,
                Quality::Medium => Quality::High,
                Quality::High => Quality::Low,
            };
        }
    }
}

fn apply_ui_font(
    fonts: Res<FontAssets>,
    mut texts: Query<&mut TextFont, (With<Text>, Added<TextFont>)>,
) {
    for mut font in &mut texts {
        font.font = fonts.body.clone().into();
    }
}

#[allow(clippy::type_complexity)]
fn style_buttons(
    mut buttons: Query<
        (
            &Hovered,
            Has<Pressed>,
            &ButtonStyle,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        With<Button>,
    >,
) {
    for (hovered, pressed, style, mut background, mut border) in &mut buttons {
        let color = if pressed {
            style.pressed
        } else if hovered.get() {
            style.hover
        } else {
            style.base
        };
        background.0 = color;
        *border = BorderColor::all(if pressed || hovered.get() {
            theme::GOLD
        } else {
            style.border
        });
    }
}

fn apply_shortcuts(
    keys: Res<ButtonInput<KeyCode>>,
    mut settings: ResMut<GameSettings>,
    mut queue: ResMut<SfxQueue>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        if settings.map_open {
            settings.map_open = false;
        } else {
            settings.menu_open = !settings.menu_open;
        }
        queue.push(Sfx::Click);
    }
    if keys.just_pressed(KeyCode::KeyM) && !settings.menu_open {
        settings.map_open = !settings.map_open;
        queue.push(Sfx::Click);
    }
}

fn touch_controls(
    time: Res<Time>,
    dpad: Query<(&DpadButton, Has<Pressed>)>,
    camera: Query<(&CameraControl, Has<Pressed>)>,
    mut touch: ResMut<GameTouchInput>,
    mut orbit: ResMut<CameraOrbit>,
) {
    let mut right = 0.0;
    let mut forward = 0.0;
    let mut sprint = false;
    for (button, pressed) in &dpad {
        if !pressed {
            continue;
        }
        match button {
            DpadButton::Forward => forward += 1.0,
            DpadButton::Back => forward -= 1.0,
            DpadButton::Left => right -= 1.0,
            DpadButton::Right => right += 1.0,
            DpadButton::Sprint => sprint = true,
        }
    }
    touch.move_x = right;
    touch.move_y = forward;
    touch.sprint = sprint;
    let dt = time.delta_secs().min(0.1);
    for (control, pressed) in &camera {
        if !pressed {
            continue;
        }
        match control {
            CameraControl::RotateLeft => orbit.yaw += 1.8 * dt,
            CameraControl::RotateRight => orbit.yaw -= 1.8 * dt,
            CameraControl::ZoomIn => orbit.distance = (orbit.distance - 8.0 * dt).clamp(5.5, 15.5),
            CameraControl::ZoomOut => orbit.distance = (orbit.distance + 8.0 * dt).clamp(5.5, 15.5),
        }
    }
}

#[allow(clippy::type_complexity)]
fn update_hud(
    session: Res<SessionState>,
    stats: Res<toph_game_core::NetStats>,
    local: Query<(&PlayerIdentity, &PlayerVitals, &Position), With<Controlled>>,
    mut fields: Query<(&HudField, &mut Text, &mut TextColor)>,
    mut bars: Query<(&BarFill, &mut Node)>,
) {
    let local = local.single().ok();
    for (field, mut text, mut color) in &mut fields {
        match field {
            HudField::Name => {
                text.0 = local
                    .map(|(identity, _, _)| identity.name.clone())
                    .or_else(|| session.auth.as_ref().map(|auth| auth.name.clone()))
                    .unwrap_or_else(|| "—".into());
            }
            HudField::Level => {
                let level = local
                    .map(|(_, vitals, _)| vitals.level)
                    .or_else(|| session.auth.as_ref().map(|auth| auth.level))
                    .unwrap_or(1);
                text.0 = format!("Guerreira · Nv. {level}");
            }
            HudField::HpValue => {
                if let Some((_, vitals, _)) = local {
                    text.0 = format!("PV {} / {}", vitals.hp.max(0), vitals.max_hp);
                }
            }
            HudField::ManaValue => {
                if let Some((_, vitals, _)) = local {
                    text.0 = format!("PM {} / {}", vitals.mana.max(0), vitals.max_mana);
                }
            }
            HudField::XpValue => {
                if let Some((_, vitals, _)) = local {
                    text.0 = format!("XP {} / {}", vitals.xp, vitals.xp_next);
                }
            }
            HudField::Crystals => {
                let crystals = local.map(|(_, v, _)| v.crystals).unwrap_or(0);
                text.0 = format!("Cristais {crystals}");
            }
            HudField::Potions => {
                let potions = local.map(|(_, v, _)| v.potions).unwrap_or(0);
                text.0 = format!("Poções {potions}");
            }
            HudField::World => {
                let world = session
                    .auth
                    .as_ref()
                    .map(|auth| auth.world_name.as_str())
                    .unwrap_or("Solmar");
                let server = if session.server_name.is_empty() {
                    "Toph Alpha"
                } else {
                    session.server_name.as_str()
                };
                text.0 = format!("{world} · {server}");
            }
            HudField::Status => {
                let rtt = if stats.rtt_ms > 0.5 {
                    format!("{:.0} ms", stats.rtt_ms)
                } else {
                    "-- ms".into()
                };
                let tick = if stats.tick_hz > 0 { stats.tick_hz } else { 60 };
                text.0 = format!("{tick} Hz · {rtt} · {:.0} FPS", stats.fps);
                color.0 = if stats.connected {
                    theme::JADE
                } else {
                    theme::CRIMSON
                };
            }
            HudField::Coordinates => {
                if let Some((_, _, position)) = local {
                    text.0 = format!("X {:.1} · Z {:.1}", position.x, position.z);
                } else {
                    text.0.clear();
                }
            }
        }
    }
    for (fill, mut node) in &mut bars {
        let Some((_, vitals, _)) = local else {
            continue;
        };
        let pct = match fill {
            BarFill::Hp => (vitals.hp as f32 / vitals.max_hp.max(1) as f32).clamp(0.0, 1.0),
            BarFill::Mana => (vitals.mana as f32 / vitals.max_mana.max(1) as f32).clamp(0.0, 1.0),
            BarFill::Xp => {
                if vitals.xp_next <= 0 {
                    0.0
                } else {
                    (vitals.xp as f32 / vitals.xp_next as f32).clamp(0.0, 1.0)
                }
            }
        };
        node.width = percent(pct * 100.0);
    }
}

fn update_notices(
    time: Res<Time>,
    mut feed: ResMut<NoticeFeed>,
    mut lines: Query<(&NoticeLine, &mut Text, &mut TextColor)>,
) {
    let dt = time.delta_secs();
    for entry in &mut feed.0 {
        entry.ttl -= dt;
    }
    feed.0.retain(|entry| entry.ttl > 0.0);
    for (line, mut text, mut color) in &mut lines {
        if let Some(entry) = feed.0.iter().rev().nth(line.0) {
            text.0 = entry.text.clone();
            color.0 = match entry.tone {
                NoticeTone::Info => theme::PARCHMENT,
                NoticeTone::Loot => theme::GOLD,
                NoticeTone::Combat => Color::srgb(1.0, 0.78, 0.62),
                NoticeTone::Error => theme::CRIMSON,
            };
        } else if !text.0.is_empty() {
            text.0.clear();
        }
    }
}

fn update_settings_values(
    settings: Res<GameSettings>,
    mut values: Query<(&SettingsValue, &mut Text)>,
) {
    for (value, mut text) in &mut values {
        text.0 = match value {
            SettingsValue::Master => format!("{:.0}%", settings.master_volume * 100.0),
            SettingsValue::Music => format!("{:.0}%", settings.music_volume * 100.0),
            SettingsValue::Sfx => format!("{:.0}%", settings.sfx_volume * 100.0),
            SettingsValue::Quality => match settings.quality {
                Quality::Low => "Baixa".into(),
                Quality::Medium => "Média".into(),
                Quality::High => "Alta".into(),
            },
        };
    }
}

fn update_overlay(
    session: Res<SessionState>,
    boot: Res<Boot>,
    mut roots: Query<&mut Visibility, (With<OverlayRoot>, Without<OverlayButtons>)>,
    mut titles: Query<&mut Text, (With<OverlayTitle>, Without<OverlayDetail>)>,
    mut details: Query<&mut Text, (With<OverlayDetail>, Without<OverlayTitle>)>,
    mut buttons: Query<&mut Visibility, (With<OverlayButtons>, Without<OverlayRoot>)>,
) {
    let playing = session.phase == SessionPhase::Playing;
    for mut visibility in &mut roots {
        *visibility = if playing {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
    }
    if playing {
        return;
    }
    let (title, detail, show_buttons) = match &session.phase {
        SessionPhase::Connecting => ("Toph", "Conectando ao servidor...".to_string(), false),
        SessionPhase::Authenticating => ("Toph", "Entrando em Solmar...".to_string(), false),
        SessionPhase::Error(code) => (
            "Não foi possível entrar",
            error_message(code).to_string(),
            true,
        ),
        SessionPhase::Disconnected => ("Conexão perdida", boot.labels.error.clone(), true),
        SessionPhase::Playing => return,
    };
    for mut text in &mut titles {
        text.0 = title.into();
    }
    for mut text in &mut details {
        text.0 = detail.clone();
    }
    for mut visibility in &mut buttons {
        *visibility = if show_buttons {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}

fn error_message(code: &str) -> &'static str {
    match code {
        "invalid_game_ticket" | "expired_game_ticket" => {
            "O ingresso do jogo não é válido. Volte à conta e entre novamente."
        }
        "ticket_already_used" => {
            "Este ingresso já foi usado. Recarregue a página para gerar outro."
        }
        "character_not_found" => "Personagem não encontrado nesta conta.",
        "character_pending_deletion" => "Este personagem está agendado para exclusão.",
        "server_unavailable" => "O reino está em manutenção no momento.",
        "already_playing" => "Este personagem já está conectado em outro lugar.",
        "account_unavailable" => "Conta indisponível. Verifique sua situação no portal.",
        _ => "Não foi possível entrar no reino. Tente novamente.",
    }
}

fn sync_windows(
    settings: Res<GameSettings>,
    mut menu: Query<&mut Visibility, (With<MenuRoot>, Without<MapRoot>)>,
    mut map: Query<&mut Visibility, (With<MapRoot>, Without<MenuRoot>)>,
) {
    for mut visibility in &mut menu {
        *visibility = if settings.menu_open {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for mut visibility in &mut map {
        *visibility = if settings.map_open && !settings.menu_open {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}

#[allow(clippy::type_complexity)]
fn adapt_viewport(
    windows: Query<&Window, With<PrimaryWindow>>,
    mut touch: Query<&mut Visibility, (With<TouchOnly>, Without<DesktopOnly>)>,
    mut desktop: Query<&mut Visibility, (With<DesktopOnly>, Without<TouchOnly>)>,
    mut compact_maps: Query<
        &mut Visibility,
        (With<CompactMap>, Without<TouchOnly>, Without<DesktopOnly>),
    >,
    mut player_panels: Query<&mut Node, (With<PlayerPanel>, Without<CompactMap>)>,
) {
    let narrow = windows
        .single()
        .is_ok_and(|window| window.resolution.width() < 900.0);
    for mut visibility in &mut touch {
        *visibility = if narrow {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for mut visibility in &mut desktop {
        *visibility = if narrow {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
    }
    for mut visibility in &mut compact_maps {
        *visibility = if narrow {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
    }
    for mut node in &mut player_panels {
        node.width = px(if narrow { 232.0 } else { 320.0 });
    }
}

#[allow(clippy::type_complexity)]
fn sync_minimap_actors(
    mut commands: Commands,
    mut views: ResMut<MapViews>,
    actors: Query<
        (
            Entity,
            Option<&PlayerIdentity>,
            Option<&MobInfo>,
            Option<&NodeInfo>,
            Option<&Controlled>,
        ),
        Or<(
            With<PlayerIdentity>,
            With<MobInfo>,
            With<NodeInfo>,
            With<toph_game_core::LootInfo>,
        )>,
    >,
) {
    let mut seen: HashSet<(u8, Entity)> = HashSet::new();
    for (entity, player, mob, node, controlled) in &actors {
        let base_color = if player.is_some() {
            if controlled.is_some() {
                theme::GOLD
            } else {
                theme::JADE
            }
        } else if mob.is_some() {
            theme::CRIMSON
        } else if node.is_some() {
            Color::srgb(0.35, 0.85, 0.95)
        } else {
            theme::GOLD
        };
        for view in 0..2u8 {
            seen.insert((view, entity));
            if views.actors.contains_key(&(view, entity)) {
                continue;
            }
            let container = views.containers[view as usize];
            let size = if view == 0 { 6.0 } else { 9.0 };
            let mut dot = Entity::PLACEHOLDER;
            commands.entity(container).with_children(|map| {
                dot = map
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            width: px(size),
                            height: px(size),
                            border_radius: BorderRadius::MAX,
                            border: UiRect::all(px(1.0)),
                            ..default()
                        },
                        BackgroundColor(base_color),
                        BorderColor::all(theme::INK),
                        MapDot {
                            actor: entity,
                            view,
                        },
                    ))
                    .id();
            });
            views.actors.insert((view, entity), dot);
        }
    }
    let stale: Vec<(u8, Entity)> = views
        .actors
        .keys()
        .filter(|key| !seen.contains(key))
        .copied()
        .collect();
    for key in stale {
        if let Some(dot) = views.actors.remove(&key) {
            commands.entity(dot).despawn();
        }
    }
}

fn update_map_dots(mut dots: Query<(&MapDot, &mut Node)>, actors: Query<&Position>) {
    for (dot, mut node) in &mut dots {
        let Ok(position) = actors.get(dot.actor) else {
            continue;
        };
        let (left, top) = map_percent(position.x, position.z);
        let size = if dot.view == 0 { 6.0 } else { 9.0 };
        let extent = if dot.view == 0 { 168.0 } else { 340.0 };
        node.left = px((left / 100.0) * extent - size / 2.0);
        node.top = px((top / 100.0) * extent - size / 2.0);
        node.width = px(size);
        node.height = px(size);
    }
}

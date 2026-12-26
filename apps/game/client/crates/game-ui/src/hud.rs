use super::*;

#[allow(clippy::type_complexity)]
pub(super) fn update_hud(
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
                text.0 = format!("XP {} / {}", session.progress.xp, session.progress.xp_next);
            }
            HudField::Crystals => {
                let crystals = session.progress.crystals;
                text.0 = format!("Cristais {crystals}");
            }
            HudField::Potions => {
                let potions = session.progress.potions;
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
                if session.progress.xp_next <= 0 {
                    0.0
                } else {
                    (session.progress.xp as f32 / session.progress.xp_next as f32).clamp(0.0, 1.0)
                }
            }
        };
        node.width = percent(pct * 100.0);
    }
}

pub(super) fn update_notices(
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

pub(super) fn player_frame(root: &mut Spawner<'_>) {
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
                    col.spawn((
                        HudField::Level,
                        label("—", 15.0, Color::srgb(0.82, 0.90, 0.86)),
                    ));
                });
            });

        panel.spawn((HudField::HpValue, label("PV 0 / 0", 13.0, theme::PARCHMENT)));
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
}

pub(super) fn world_status(root: &mut Spawner<'_>) {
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
        top.spawn((
            HudField::Status,
            label("60 Hz · -- ms · 60 FPS", 13.0, theme::JADE),
        ));
        top.spawn((HudField::Coordinates, label("", 12.0, theme::MUTED)));
    });
}

pub(super) fn notices(root: &mut Spawner<'_>) {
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
}

pub(super) fn action_bar(root: &mut Spawner<'_>) {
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
}

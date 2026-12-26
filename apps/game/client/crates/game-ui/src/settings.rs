use super::*;

pub(super) fn settings_row(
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

pub(super) fn on_adjust_setting(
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

pub(super) fn update_settings_values(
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

pub(super) fn settings_window(root: &mut Spawner<'_>) {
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
                                "WASD mover · Shift correr · Espaço atacar · F habilidade · E coletar · R poção · V câmera · M mapa · G montar · PgUp/PgDn voar · H modo · X PvP",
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
                            ui_button(row,"BOLSA E MERCADO",166.,42.,false).observe(town::open);
                            ui_button(row, "FECHAR", 120.0, 42.0, true)
                                .observe(on_close_menu);
                            ui_button(row, "SAIR PARA A CONTA", 200.0, 42.0, false)
                                .observe(on_exit);
                        });
                    });
            });
}

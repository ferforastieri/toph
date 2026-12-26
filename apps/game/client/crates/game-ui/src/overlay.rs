use super::*;

pub(super) fn on_retry(_: On<Activate>, mut queue: ResMut<SfxQueue>) {
    queue.push(Sfx::Click);
    reload_page();
}

pub(super) fn on_exit(_: On<Activate>, boot: Res<Boot>, mut queue: ResMut<SfxQueue>) {
    queue.push(Sfx::Click);
    navigate_to(&boot.exit_url);
}

pub(super) fn update_overlay(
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
        SessionPhase::Disconnected => (
            "Conexão perdida",
            format!(
                "{} Verifique o acesso a WebTransport (HTTP/3 e UDP).",
                boot.labels.error
            ),
            true,
        ),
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

pub(super) fn error_message(code: &str) -> &'static str {
    match code {
        "invalid_transport" => "Endereço ou certificado WebTransport inválido.",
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

pub(super) fn connection_overlay(root: &mut Spawner<'_>, boot: &Boot) {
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
                    ui_button(row, "TENTAR NOVAMENTE", 190.0, 44.0, true).observe(on_retry);
                    ui_button(row, "VOLTAR À CONTA", 180.0, 44.0, false).observe(on_exit);
                });
                card.spawn(label(&boot.server_name, 12.0, theme::MUTED));
            });
    });
}

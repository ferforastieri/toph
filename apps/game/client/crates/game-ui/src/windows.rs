use super::*;

pub(super) fn on_open_menu(
    _: On<Activate>,
    mut settings: ResMut<GameSettings>,
    mut queue: ResMut<SfxQueue>,
) {
    settings.menu_open = true;
    queue.push(Sfx::Click);
}

pub(super) fn on_close_menu(
    _: On<Activate>,
    mut settings: ResMut<GameSettings>,
    mut queue: ResMut<SfxQueue>,
) {
    settings.menu_open = false;
    queue.push(Sfx::Click);
}

pub(super) fn on_toggle_map(
    _: On<Activate>,
    mut settings: ResMut<GameSettings>,
    mut queue: ResMut<SfxQueue>,
) {
    settings.map_open = !settings.map_open;
    queue.push(Sfx::Click);
}

pub(super) fn on_close_map(
    _: On<Activate>,
    mut settings: ResMut<GameSettings>,
    mut queue: ResMut<SfxQueue>,
) {
    settings.map_open = false;
    queue.push(Sfx::Click);
}

pub(super) fn apply_shortcuts(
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

pub(super) fn sync_windows(
    town: Res<town::Panel>,
    settings: Res<GameSettings>,
    mut menu: Query<&mut Visibility, (With<MenuRoot>, Without<MapRoot>)>,
    mut map: Query<&mut Visibility, (With<MapRoot>, Without<MenuRoot>)>,
) {
    for mut visibility in &mut menu {
        *visibility = if settings.menu_open && !town.open {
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
pub(super) fn adapt_viewport(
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

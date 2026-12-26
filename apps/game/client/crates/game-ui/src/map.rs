use super::*;

pub(super) fn map_percent(x: f32, z: f32) -> (f32, f32) {
    let left = ((x.clamp(-MAP_EXTENT, MAP_EXTENT) + MAP_EXTENT) / (MAP_EXTENT * 2.0)) * 100.0;
    let top = ((z.clamp(-MAP_EXTENT, MAP_EXTENT) + MAP_EXTENT) / (MAP_EXTENT * 2.0)) * 100.0;
    (left, top)
}

pub(super) fn spawn_map_view(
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

#[allow(clippy::type_complexity)]
pub(super) fn sync_minimap_actors(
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

pub(super) fn update_map_dots(mut dots: Query<(&MapDot, &mut Node)>, actors: Query<&Position>) {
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

pub(super) fn minimap(root: &mut Spawner<'_>, world: &GameWorldMap) -> Entity {
    let mut compact_map = Entity::PLACEHOLDER;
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
                theme::HudPanel,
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
                ui_button(row, "MAPA", 88.0, 38.0, false).observe(on_toggle_map);
                ui_button(row, "MENU", 88.0, 38.0, false).observe(on_open_menu);
            });
    });

    compact_map
}

pub(super) fn map_window(root: &mut Spawner<'_>, world: &GameWorldMap) -> Entity {
    let mut full_map = Entity::PLACEHOLDER;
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
                ui_button(card, "FECHAR MAPA", 170.0, 40.0, true).observe(on_close_map);
            });
    });

    full_map
}

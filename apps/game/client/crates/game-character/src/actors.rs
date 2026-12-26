use super::*;

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn spawn_player_visual(
    mut commands: Commands,
    scenes: Res<SceneAssets>,
    fonts: Res<FontAssets>,
    visuals: Res<VisualAssets>,
    players: Query<
        (Entity, &Position, &PlayerIdentity, &PlayerVitals),
        (
            Without<PlayerVisual>,
            Or<(With<Predicted>, With<Interpolated>)>,
        ),
    >,
) {
    for (entity, position, identity, vitals) in &players {
        let y = ground_height(position.x, position.z);
        commands
            .entity(entity)
            .insert((
                PlayerVisual,
                Transform::from_xyz(position.x, y, position.z),
                GlobalTransform::default(),
                Visibility::default(),
                VisualRoot {
                    yaw: std::f32::consts::PI,
                    last: *position,
                    speed: 0.0,
                },
            ))
            .with_children(|parent| {
                parent.spawn((
                    WorldAssetRoot(scenes.knight.clone()),
                    HeroScene {
                        owner: entity,
                        kind: VisualKind::Player,
                    },
                    Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::splat(HERO_SCALE)),
                ));
                parent.spawn((
                    Mesh3d(visuals.shadow_mesh.clone()),
                    MeshMaterial3d(visuals.shadow_material.clone()),
                    Transform::from_xyz(0.0, 0.035, 0.0).with_scale(Vec3::new(0.62, 1.0, 0.62)),
                    ShadowBlob,
                ));
            });
        commands.spawn((
            NameplateLabel {
                owner: entity,
                kind: VisualKind::Player,
            },
            Node {
                position_type: PositionType::Absolute,
                width: px(340.0),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Text::new(format!("{} · Nv. {}", identity.name, vitals.level)),
            TextFont {
                font: fonts.display_bold.clone().into(),
                font_size: FontSize::Px(15.0),
                ..default()
            },
            TextColor(theme::PARCHMENT),
            TextShadow::default(),
            ZIndex(-1),
        ));
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn spawn_mob_visual(
    mut commands: Commands,
    scenes: Res<SceneAssets>,
    fonts: Res<FontAssets>,
    visuals: Res<VisualAssets>,
    mobs: Query<(Entity, &Position, &MobInfo), (Without<MobVisual>, Without<PlayerVisual>)>,
) {
    for (entity, position, info) in &mobs {
        let y = ground_height(position.x, position.z);
        let initial_yaw = (-position.x).atan2(-position.z);
        commands
            .entity(entity)
            .insert((
                MobVisual,
                Transform::from_xyz(position.x, y, position.z)
                    .with_rotation(Quat::from_rotation_y(initial_yaw + MODEL_YAW_OFFSET)),
                GlobalTransform::default(),
                Visibility::default(),
                VisualRoot {
                    yaw: initial_yaw,
                    last: *position,
                    speed: 0.0,
                },
            ))
            .with_children(|parent| {
                parent.spawn((
                    WorldAssetRoot(scenes.knight.clone()),
                    HeroScene {
                        owner: entity,
                        kind: VisualKind::Mob,
                    },
                    Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::splat(HERO_SCALE * 1.06)),
                ));
                parent.spawn((
                    Mesh3d(visuals.shadow_mesh.clone()),
                    MeshMaterial3d(visuals.shadow_material.clone()),
                    Transform::from_xyz(0.0, 0.035, 0.0).with_scale(Vec3::new(0.68, 1.0, 0.68)),
                    ShadowBlob,
                ));
            });
        commands.spawn((
            NameplateLabel {
                owner: entity,
                kind: VisualKind::Mob,
            },
            Node {
                position_type: PositionType::Absolute,
                width: px(260.0),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Text::new(format!("Sombra · Nv. {}", info.level)),
            TextFont {
                font: fonts.display.clone().into(),
                font_size: FontSize::Px(14.0),
                ..default()
            },
            TextColor(Color::srgb(0.82, 0.90, 0.97)),
            TextShadow::default(),
            ZIndex(-1),
        ));
    }
}

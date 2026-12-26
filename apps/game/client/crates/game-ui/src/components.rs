use super::*;

pub(super) fn ui_button<'a>(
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
            // Keep the same pointer target when pressing the caption or the padding.
            Pickable::IGNORE,
            Text::new(label),
            TextFont {
                font_size: FontSize::Px(font_size),
                ..default()
            },
            TextColor(theme::PARCHMENT),
        )],
    ))
}

pub(super) fn label(text: &str, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(text),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
    )
}

pub(super) fn panel_node(width: f32) -> Node {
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

pub(super) fn apply_ui_font(
    fonts: Res<FontAssets>,
    mut texts: Query<&mut TextFont, (With<Text>, Added<TextFont>)>,
) {
    for mut font in &mut texts {
        font.font = fonts.body.clone().into();
    }
}

#[allow(clippy::type_complexity)]
pub(super) fn style_buttons(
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

pub(super) fn gauge(
    parent: &mut Spawner<'_>,
    field: HudField,
    caption: &'static str,
    fill: BarFill,
    height: f32,
    color: Color,
    track: Color,
) {
    parent.spawn((field, label(caption, 13., theme::PARCHMENT)));
    let radius = BorderRadius::all(px(height * 0.5));
    parent
        .spawn((
            Node {
                width: percent(100.),
                height: px(height),
                border_radius: radius,
                ..default()
            },
            BackgroundColor(track),
        ))
        .with_children(|bar| {
            bar.spawn((
                fill,
                Node {
                    width: percent(0.),
                    height: percent(100.),
                    border_radius: radius,
                    ..default()
                },
                BackgroundColor(color),
            ));
        });
}

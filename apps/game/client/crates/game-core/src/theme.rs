use bevy::prelude::Color;

pub const INK: Color = Color::srgb(0.025, 0.085, 0.075);
pub const PANEL: Color = Color::srgba(0.02, 0.09, 0.08, 0.86);
pub const PANEL_LIGHT: Color = Color::srgba(0.06, 0.18, 0.16, 0.9);
pub const JADE: Color = Color::srgb(0.22, 0.76, 0.60);
pub const JADE_DARK: Color = Color::srgb(0.06, 0.34, 0.29);
pub const GOLD: Color = Color::srgb(0.95, 0.76, 0.40);
pub const PARCHMENT: Color = Color::srgb(0.96, 0.91, 0.80);
pub const MUTED: Color = Color::srgb(0.68, 0.76, 0.72);
pub const CRIMSON: Color = Color::srgb(0.88, 0.30, 0.28);
pub const MANA: Color = Color::srgb(0.36, 0.60, 0.97);
pub const XP: Color = Color::srgb(0.95, 0.74, 0.30);
pub const HP: Color = Color::srgb(0.82, 0.26, 0.26);

/// World labels must stay clear of these HUD panels.
#[derive(bevy::prelude::Component)]
pub struct HudPanel;

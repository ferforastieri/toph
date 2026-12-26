use bevy::asset::AssetPath;
use bevy::gltf::GltfAssetLabel;
use bevy::prelude::*;

pub const HERO_MODEL: &str = "characters/knight.glb";
pub const FONT_BODY: &str = "fonts/DejaVuSans.ttf";
pub const FONT_DISPLAY: &str = "fonts/DejaVuSerif.ttf";
pub const FONT_DISPLAY_BOLD: &str = "fonts/DejaVuSerif-Bold.ttf";
pub const AMBIENT_MUSIC: &str = "audio/ambient_solmar.wav";
pub const SFX_SWING: &str = "audio/swing.wav";
pub const SFX_HIT: &str = "audio/hit.wav";
pub const SFX_PICKUP: &str = "audio/pickup.wav";
pub const SFX_HEAL: &str = "audio/heal.wav";
pub const SFX_LEVELUP: &str = "audio/levelup.wav";
pub const SFX_CLICK: &str = "audio/ui_click.wav";
pub const SFX_ERROR: &str = "audio/error.wav";

pub fn gltf_scene(path: &'static str) -> AssetPath<'static> {
    GltfAssetLabel::Scene(0).from_asset(path)
}

pub fn gltf_animation(path: &'static str, index: u32) -> AssetPath<'static> {
    GltfAssetLabel::Animation(index as usize).from_asset(path)
}

#[derive(Resource, Clone)]
pub struct SceneAssets {
    pub knight: Handle<WorldAsset>,
}

#[derive(Resource, Clone)]
pub struct FontAssets {
    pub body: Handle<Font>,
    pub display: Handle<Font>,
    pub display_bold: Handle<Font>,
}

pub struct GameAssetsPlugin;

impl Plugin for GameAssetsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, load_scene_assets);
    }
}

fn load_scene_assets(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(SceneAssets {
        knight: asset_server.load(gltf_scene(HERO_MODEL)),
    });
    commands.insert_resource(FontAssets {
        body: asset_server.load(FONT_BODY),
        display: asset_server.load(FONT_DISPLAY),
        display_bold: asset_server.load(FONT_DISPLAY_BOLD),
    });
}

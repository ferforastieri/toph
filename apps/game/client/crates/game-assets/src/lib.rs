use bevy::asset::AssetPath;
use bevy::gltf::GltfAssetLabel;
use bevy::prelude::*;
use serde::Deserialize;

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

#[derive(Clone, Debug, Deserialize, Resource)]
#[serde(rename_all = "camelCase")]
pub struct Boot {
    pub endpoint: String,
    pub ticket: String,
    pub character: BootCharacter,
    pub server_id: String,
    pub server_name: String,
    pub locale: String,
    pub exit_url: String,
    #[serde(default)]
    pub labels: BootLabels,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BootCharacter {
    pub id: String,
    pub name: String,
    pub archetype: String,
    pub level: i64,
    pub hp_percent: i64,
    pub mana_percent: i64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BootLabels {
    #[serde(default = "default_unsupported")]
    pub unsupported: String,
    #[serde(default = "default_error")]
    pub error: String,
    #[serde(default = "default_retry")]
    pub retry: String,
    #[serde(default = "default_exit")]
    pub exit: String,
}

impl Default for BootLabels {
    fn default() -> Self {
        Self {
            unsupported: default_unsupported(),
            error: default_error(),
            retry: default_retry(),
            exit: default_exit(),
        }
    }
}

fn default_unsupported() -> String {
    "WebGL 2 indisponível neste navegador.".into()
}
fn default_error() -> String {
    "Não foi possível manter a conexão com o jogo.".into()
}
fn default_retry() -> String {
    "Tentar novamente".into()
}
fn default_exit() -> String {
    "Voltar à conta".into()
}

pub fn load_boot() -> Option<Boot> {
    #[cfg(target_arch = "wasm32")]
    {
        let window = web_sys::window()?;
        let value =
            js_sys::Reflect::get(&window, &wasm_bindgen::JsValue::from_str("__TOPH_BOOT__"))
                .ok()?;
        let json = if let Some(text) = value.as_string() {
            text
        } else if !value.is_undefined() && !value.is_null() {
            js_sys::JSON::stringify(&value).ok()?.as_string()?
        } else {
            return None;
        };
        serde_json::from_str(&json).ok()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let endpoint = std::env::var("TOPH_BOOT_ENDPOINT").ok()?;
        let ticket = std::env::var("TOPH_BOOT_TICKET").ok()?;
        let character_id = std::env::var("TOPH_BOOT_CHARACTER").unwrap_or_else(|_| "local".into());
        Some(Boot {
            endpoint,
            ticket,
            character: BootCharacter {
                id: character_id,
                name: "Viajante".into(),
                archetype: "warrior".into(),
                level: 1,
                hp_percent: 100,
                mana_percent: 100,
            },
            server_id: "toph-alpha".into(),
            server_name: "Toph Alpha".into(),
            locale: "pt".into(),
            exit_url: "/pt/conta".into(),
            labels: BootLabels::default(),
        })
    }
}

#[cfg(target_arch = "wasm32")]
pub fn hide_page_overlay() {
    if let Some(document) = web_sys::window().and_then(|window| window.document())
        && let Some(element) = document.get_element_by_id("toph-game-overlay")
    {
        let _ = element.set_attribute("style", "display:none");
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn hide_page_overlay() {}

#[cfg(target_arch = "wasm32")]
pub fn reload_page() {
    if let Some(window) = web_sys::window() {
        let _ = window.location().reload();
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn reload_page() {}

#[cfg(target_arch = "wasm32")]
pub fn navigate_to(url: &str) {
    if let Some(window) = web_sys::window() {
        let _ = window.location().set_href(url);
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn navigate_to(_url: &str) {}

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

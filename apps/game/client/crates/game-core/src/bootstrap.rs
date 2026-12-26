use bevy::prelude::{Deref, Resource};
#[cfg(not(target_arch = "wasm32"))]
use play::{BootCharacter, BootLabels};
use toph_protocol::play;

#[derive(Resource, Deref)]
pub struct Boot(pub play::Boot);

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
        serde_json::from_str(&json).ok().map(Boot)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let endpoint = std::env::var("TOPH_BOOT_ENDPOINT").ok()?;
        let ticket = std::env::var("TOPH_BOOT_TICKET").ok()?;
        let character_id = std::env::var("TOPH_BOOT_CHARACTER").unwrap_or_else(|_| "local".into());
        Some(Boot(play::Boot {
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
        }))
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

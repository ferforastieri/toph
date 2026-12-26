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
            certificate_digest: std::env::var("TOPH_BOOT_CERT_DIGEST").ok()?,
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

pub fn valid_transport(boot: &Boot) -> bool {
    play::valid_endpoint(&boot.endpoint, false)
        && ((cfg!(target_arch = "wasm32") && boot.certificate_digest.is_empty())
            || play::valid_digest(&boot.certificate_digest))
}

// A reload returns to the authenticated portal to obtain a fresh one-use ticket.
// Bound the number of retries across page loads, even on a flapping network.
#[cfg(target_arch = "wasm32")]
pub fn retry_connection(boot: &Boot, reset: bool) {
    let Some(storage) = web_sys::window().and_then(|w| w.session_storage().ok().flatten()) else {
        return;
    };
    let key = format!("toph:retry:{}:{}", boot.server_id, boot.character.id);
    if reset {
        let _ = storage.remove_item(&key);
        return;
    }
    let tries = storage
        .get_item(&key)
        .ok()
        .flatten()
        .and_then(|v| v.parse::<u8>().ok())
        .unwrap_or_default();
    if tries < 2 && storage.set_item(&key, &(tries + 1).to_string()).is_ok() {
        reload_page();
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn retry_connection(_: &Boot, _: bool) {}

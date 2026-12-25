#[cfg(target_arch = "wasm32")]
mod platform {
    use wasm_bindgen::JsCast;

    fn set_text(id: &str, text: &str) {
        let Some(document) = web_sys::window().and_then(|window| window.document()) else {
            return;
        };
        if let Some(element) = document.get_element_by_id(id) {
            element.set_text_content(Some(text));
        }
    }

    fn set_display(id: &str, display: &str) {
        let Some(document) = web_sys::window().and_then(|window| window.document()) else {
            return;
        };
        if let Some(element) = document.get_element_by_id(id)
            && let Some(html) = element.dyn_ref::<web_sys::HtmlElement>()
        {
            let _ = html.style().set_property("display", display);
        }
    }

    fn remove_hidden(id: &str) {
        let Some(document) = web_sys::window().and_then(|window| window.document()) else {
            return;
        };
        if let Some(element) = document.get_element_by_id(id) {
            let _ = element.remove_attribute("hidden");
            if let Some(html) = element.dyn_ref::<web_sys::HtmlElement>() {
                let _ = html.style().set_property("display", "");
            }
        }
    }

    pub fn show_error(message: &str) {
        set_text("toph-game-status", message);
        set_display("toph-game-overlay", "grid");
        remove_hidden("toph-game-retry");
        set_display("toph-game-hud", "none");
        if let Some(body) = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.body())
        {
            let _ = body.set_attribute("data-game-status", "error");
        }
    }

    pub fn show_ready(status: &str, position: &str) {
        set_display("toph-game-overlay", "none");
        remove_hidden("toph-game-hud");
        set_display("toph-game-hud", "block");
        set_text("toph-hud-status", status);
        set_text("toph-hud-position", position);
        if let Some(body) = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.body())
        {
            let _ = body.set_attribute("data-game-status", "ready");
        }
        if let Some(canvas) = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.get_element_by_id("toph-game"))
            .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
        {
            let _ = canvas.focus();
        }
    }

    pub fn set_hud(status: &str, position: &str) {
        set_text("toph-hud-status", status);
        set_text("toph-hud-position", position);
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod platform {
    pub fn show_error(_message: &str) {}
    pub fn show_ready(_status: &str, _position: &str) {}
    pub fn set_hud(_status: &str, _position: &str) {}
}

pub use platform::{set_hud, show_error, show_ready};

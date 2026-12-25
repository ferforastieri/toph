use std::sync::{Arc, Mutex};

use serde_json::Value;

#[derive(Clone, Default)]
pub struct NetInbox {
    queue: Arc<Mutex<Vec<String>>>,
}

impl NetInbox {
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub fn push(&self, message: String) {
        if let Ok(mut queue) = self.queue.lock() {
            queue.push(message);
        }
    }

    pub fn drain(&self) -> Vec<String> {
        match self.queue.lock() {
            Ok(mut queue) => std::mem::take(&mut *queue),
            Err(_) => Vec::new(),
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod platform {
    use super::*;
    use std::cell::RefCell;
    use wasm_bindgen::JsCast;
    use wasm_bindgen::closure::Closure;
    use web_sys::{CloseEvent, Event, MessageEvent, WebSocket};

    thread_local! {
        static SOCKET: RefCell<Option<WebSocket>> = const { RefCell::new(None) };
    }

    pub fn connect(endpoint: &str, inbox: &NetInbox) -> Result<(), String> {
        let socket = WebSocket::new(endpoint).map_err(|_| "websocket_create".to_string())?;
        let inbox_open = inbox.clone();
        let onopen = Closure::<dyn FnMut(Event)>::new(move |_| {
            inbox_open.push("{\"__event\":\"open\"}".to_string());
        });
        socket.set_onopen(Some(onopen.as_ref().unchecked_ref()));
        onopen.forget();

        let inbox_message = inbox.clone();
        let onmessage = Closure::<dyn FnMut(MessageEvent)>::new(move |event: MessageEvent| {
            if let Some(text) = event.data().as_string() {
                inbox_message.push(text);
            }
        });
        socket.set_onmessage(Some(onmessage.as_ref().unchecked_ref()));
        onmessage.forget();

        let inbox_error = inbox.clone();
        let onerror = Closure::<dyn FnMut(Event)>::new(move |_| {
            inbox_error.push("{\"__event\":\"error\"}".to_string());
        });
        socket.set_onerror(Some(onerror.as_ref().unchecked_ref()));
        onerror.forget();

        let inbox_close = inbox.clone();
        let onclose = Closure::<dyn FnMut(CloseEvent)>::new(move |_| {
            inbox_close.push("{\"__event\":\"close\"}".to_string());
        });
        socket.set_onclose(Some(onclose.as_ref().unchecked_ref()));
        onclose.forget();

        SOCKET.with(|slot| *slot.borrow_mut() = Some(socket));
        Ok(())
    }

    pub fn send_json(value: &Value) -> Result<(), String> {
        let text = value.to_string();
        SOCKET.with(|slot| {
            let borrow = slot.borrow();
            let Some(socket) = borrow.as_ref() else {
                return Err("not_connected".to_string());
            };
            socket
                .send_with_str(&text)
                .map_err(|_| "send_failed".to_string())
        })
    }

    pub fn close() {
        SOCKET.with(|slot| {
            if let Some(socket) = slot.borrow_mut().take() {
                let _ = socket.close();
            }
        });
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod platform {
    use super::*;

    pub fn connect(_endpoint: &str, _inbox: &NetInbox) -> Result<(), String> {
        Err("only_web".to_string())
    }

    pub fn send_json(_value: &Value) -> Result<(), String> {
        Err("only_web".to_string())
    }

    pub fn close() {}
}

pub use platform::{close, connect, send_json};

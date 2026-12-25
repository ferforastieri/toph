use bevy::prelude::Resource;
use serde::Deserialize;

#[allow(dead_code)]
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
    pub labels: BootLabels,
}

#[allow(dead_code)]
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

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BootLabels {
    pub unsupported: String,
    pub error: String,
    pub retry: String,
    pub exit: String,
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
        let _ = std::marker::PhantomData::<()>;
        None
    }
}

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct LayoutModule {
    pub model: String,
    pub x: f32,
    pub z: f32,
    pub yaw_deg: f32,
    pub half_width: f32,
    pub half_depth: f32,
    pub height: f32,
}

pub fn parse_layout(source: &str) -> Vec<LayoutModule> {
    let mut modules = Vec::new();
    for line in source.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 7 || parts[0] == "quay" {
            continue;
        }
        let Ok(x) = parts[1].parse::<f32>() else {
            continue;
        };
        let Ok(z) = parts[2].parse::<f32>() else {
            continue;
        };
        let Ok(yaw_deg) = parts[3].parse::<f32>() else {
            continue;
        };
        let Ok(half_width) = parts[4].parse::<f32>() else {
            continue;
        };
        let Ok(half_depth) = parts[5].parse::<f32>() else {
            continue;
        };
        let Ok(height) = parts[6].parse::<f32>() else {
            continue;
        };
        modules.push(LayoutModule {
            model: parts[0].to_string(),
            x,
            z,
            yaw_deg,
            half_width,
            half_depth,
            height,
        });
    }
    modules
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_skips_comments_and_quay() {
        let modules = parse_layout("# header\nquay 0 -12 0 72 80 0\nsol 0 -21 0 2.73 0 3\n");
        assert_eq!(modules.len(), 1);
        assert_eq!(modules[0].model, "sol");
        assert_eq!(modules[0].x, 0.0);
        assert_eq!(modules[0].z, -21.0);
    }

    #[test]
    fn bundled_layout_has_solmar_landmarks() {
        let modules = parse_layout(include_str!("../assets/solmar/layout.txt"));
        assert!(modules.len() > 100);
        assert!(modules.iter().any(|item| item.model == "sol"));
        assert!(modules.iter().any(|item| item.model == "mare"));
    }
}

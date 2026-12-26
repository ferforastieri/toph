use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quality {
    Low,
    Medium,
    High,
}

#[derive(Resource, Clone, Debug)]
pub struct GameSettings {
    pub master_volume: f32,
    pub music_volume: f32,
    pub sfx_volume: f32,
    pub quality: Quality,
    pub menu_open: bool,
    pub map_open: bool,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            master_volume: 0.8,
            music_volume: 0.55,
            sfx_volume: 0.8,
            quality: Quality::Medium,
            menu_open: false,
            map_open: false,
        }
    }
}

impl GameSettings {
    pub fn music_gain(&self) -> f32 {
        self.master_volume * self.music_volume
    }

    pub fn sfx_gain(&self) -> f32 {
        self.master_volume * self.sfx_volume
    }
}

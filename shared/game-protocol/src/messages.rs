use serde::{Deserialize, Serialize};
use toph_simulation::{PlayerProgress, Position};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthRequest {
    pub ticket: String,
    pub character_id: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum AuthResult {
    Ok(AuthSuccess),
    Error { code: String },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AuthSuccess {
    pub character_id: String,
    pub name: String,
    pub archetype: String,
    pub world_id: String,
    pub world_name: String,
    pub server_time_tick: u64,
    pub tick_rate_hz: u32,
    pub position: Position,
    pub level: i32,
    pub hp: i32,
    pub max_hp: i32,
    pub mana: i32,
    pub max_mana: i32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GameEvent {
    Progress {
        character_id: String,
        progress: PlayerProgress,
    },
    Notice {
        text: String,
        tone: NoticeTone,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NoticeTone {
    Info,
    Loot,
    Combat,
    Error,
}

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
    Town(TownView),
    Party {
        members: Vec<String>,
        invitation: String,
    },
    Timing {
        hz: u32,
        peak_us: u32,
    },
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

/// Ordered requests. Prices are per potion, in whole crystals. Identity and
/// balances always come from the authenticated server session.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum TownRequest {
    Browse(u32),
    List {
        price: i64,
        recipient: Option<String>,
    },
    Buy(String),
    Cancel(String),
    Collect,
    ToggleCharm,
    FoundClan,
    LeaveClan,
    Invite {
        character: String,
        clan: bool,
    },
    Accept,
    LeaveParty,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CharacterSheet {
    pub level: i32,
    pub skill: String,
    pub cost: i64,
    pub cooldown_secs: u64,
    pub physical_attack: i64,
    pub magic_attack: i64,
    pub physical_defense: i64,
    pub magic_defense: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TownView {
    pub sheet: CharacterSheet,
    pub message: String,
    pub offers: Vec<Offer>,
    pub band: Option<(i64, i64)>,
    pub clan: String,
    pub charm: bool,
    pub earned: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Offer {
    pub key: String,
    pub price: i64,
    pub mine: bool,
    pub clan_only: bool,
}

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
    ClanPage(u32),
    ManageClan {
        clan: String,
        character: String,
        action: ClanAction,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClanAction {
    Promote,
    Demote,
    Remove,
    Transfer,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClanRank {
    Leader,
    Officer,
    #[default]
    Member,
}

impl ClanRank {
    pub fn from_db(rank: &str) -> Self {
        match rank {
            "leader" => Self::Leader,
            "officer" => Self::Officer,
            _ => Self::Member,
        }
    }
    pub fn may_manage(self, target: Self, action: ClanAction) -> bool {
        match action {
            ClanAction::Remove => {
                self == Self::Leader && target != Self::Leader
                    || self == Self::Officer && target == Self::Member
            }
            ClanAction::Transfer => self == Self::Leader && target != Self::Leader,
            ClanAction::Promote => self == Self::Leader && target == Self::Member,
            ClanAction::Demote => self == Self::Leader && target == Self::Officer,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ClanPeer {
    pub character: String,
    pub name: String,
    pub rank: ClanRank,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CharacterSheet {
    pub level: i32,
    pub skill: String,
    pub effect: String,
    pub potion_heal: i32,
    pub charm_defense: i64,
    pub cost: i64,
    pub cooldown_secs: u64,
    pub physical_attack: i64,
    pub magic_attack: i64,
    pub physical_defense: i64,
    pub magic_defense: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TownView {
    pub rank: ClanRank,
    pub peers: Vec<ClanPeer>,
    pub roster_page: u32,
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

#[cfg(test)]
mod tests {
    use super::{ClanAction::*, ClanRank::*};

    #[test]
    fn roster_controls_follow_the_server_hierarchy() {
        for action in [Promote, Demote, Transfer, Remove] {
            for rank in [Leader, Officer, Member] {
                assert!(!Member.may_manage(rank, action));
                assert!(!rank.may_manage(Leader, action));
                assert_eq!(
                    Officer.may_manage(rank, action),
                    rank == Member && action == Remove
                );
            }
        }
        assert!(Leader.may_manage(Member, Promote));
        assert!(Leader.may_manage(Officer, Demote));
        assert!(Leader.may_manage(Officer, Transfer));
        assert!(Leader.may_manage(Member, Transfer));
        assert!(Leader.may_manage(Officer, Remove));
        assert!(!Leader.may_manage(Member, Demote));
        assert!(!Leader.may_manage(Officer, Promote));
    }
}

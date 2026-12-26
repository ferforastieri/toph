use super::*;

#[derive(Clone, Debug)]
pub struct NoticeEntry {
    pub text: String,
    pub tone: NoticeTone,
    pub ttl: f32,
}

#[derive(Resource, Default)]
pub struct NoticeFeed(pub Vec<NoticeEntry>);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sfx {
    Click,
    Swing,
    Hit,
    Pickup,
    Heal,
    LevelUp,
    Error,
}

#[derive(Resource, Default)]
pub struct SfxQueue(pub Vec<Sfx>);

impl SfxQueue {
    pub fn push(&mut self, sfx: Sfx) {
        if self.0.len() >= 12 {
            self.0.remove(0);
        }
        self.0.push(sfx);
    }
}

impl NoticeFeed {
    pub fn push(&mut self, text: String, tone: NoticeTone) {
        if self.0.len() >= 6 {
            self.0.remove(0);
        }
        self.0.push(NoticeEntry {
            text,
            tone,
            ttl: 5.0,
        });
    }
}

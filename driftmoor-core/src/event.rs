//! What the simulation tells the presentation layer. The sim pushes `Event`s onto
//! `GameState::events`; the frame loop drains them once per frame and turns them into sound
//! (and, as later steps move more over, hitsplats, XP drops and click feedback).
//!
//! The chat history stays game state: game messages and bot chat both live in `chat_log`,
//! and the UI only draws it.

/// A sound effect, named for what happened rather than for a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sfx {
    HitDamage,
    HitZero,
    ChopMine,
    LevelUp,
    Coins,
    /// The alert chime (Settings > Alerts).
    Alert,
    /// A chest's reward jingle.
    Reward,
}

impl Sfx {
    /// The splat sound for a hit of `dmg`.
    pub fn hit(dmg: u32) -> Self {
        if dmg > 0 {
            Sfx::HitDamage
        } else {
            Sfx::HitZero
        }
    }
}

/// Moments worth an automatic screenshot (Settings > Media).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shot {
    LevelUp,
    Quest,
    BossKill,
}

impl Shot {
    /// The words added to the file name.
    pub fn tag(self) -> &'static str {
        match self {
            Shot::LevelUp => "Level up",
            Shot::Quest => "Quest",
            Shot::BossKill => "Boss kill",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// A moment the player may want a screenshot of.
    Screenshot(Shot),
    Sound(Sfx),
    /// Background music switched on (`true`) or off.
    Music(bool),
    /// Fade over to this music track (`crate::music::TRACKS`).
    Track(crate::music::TrackId),
    /// Something the player asked to be told about: flash the edge of the game view.
    Alert,
}

//! Every player option in one place. It is saved with the character, so each character
//! keeps its own. New options go here with a default, so older saves still load.

use serde::{Deserialize, Serialize};

/// Which messages the chat box shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ChatFilter {
    #[default]
    All,
    /// Game messages only.
    Game,
    /// What players and bots say, without trade offers.
    Public,
    Trade,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub music_muted: bool,
    pub chat_filter: ChatFilter,
    /// Fight back when attacked while idle. On by default, as in OSRS.
    pub auto_retaliate: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            music_muted: false,
            chat_filter: ChatFilter::default(),
            auto_retaliate: true,
        }
    }
}

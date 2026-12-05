//! Every player option in one place. It is saved with the character, so each character
//! keeps its own. New options go here with a default, so older saves still load.

use serde::{Deserialize, Serialize};

/// How many game messages the chat shows: all of them, all but the repetitive skilling
/// lines, or none. https://oldschool.runescape.wiki/w/Update:The_Game_Filter_is_Here!
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum GameFilter {
    On,
    #[default]
    Filtered,
    Off,
}

impl GameFilter {
    pub fn next(self) -> Self {
        match self {
            GameFilter::On => GameFilter::Filtered,
            GameFilter::Filtered => GameFilter::Off,
            GameFilter::Off => GameFilter::On,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            GameFilter::On => "on",
            GameFilter::Filtered => "filtered",
            GameFilter::Off => "off",
        }
    }

    /// Whether a game message shows: `spam` marks a repetitive skilling line.
    pub fn shows(self, spam: bool) -> bool {
        match self {
            GameFilter::On => true,
            GameFilter::Filtered => !spam,
            GameFilter::Off => false,
        }
    }
}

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

/// Where "Attack" goes in the menu for a monster or a player.
/// https://oldschool.runescape.wiki/w/Update:Coal_%26_gem_bags_and_Attack_options
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AttackOption {
    /// The left-click on anything up to your own combat level; above it, "Walk here" is.
    #[default]
    DependsOnLevel,
    AlwaysRightClick,
    LeftClickWhereAvailable,
    Hidden,
}

/// Where one "Attack" option lands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttackPlacement {
    /// With the other default options, ahead of "Walk here".
    LeftClick,
    /// After "Walk here", so only a right-click reaches it.
    RightClick,
    Hidden,
}

impl AttackOption {
    pub fn placement(self, target_level: u32, player_level: u32) -> AttackPlacement {
        match self {
            AttackOption::DependsOnLevel if target_level > player_level => {
                AttackPlacement::RightClick
            }
            AttackOption::DependsOnLevel | AttackOption::LeftClickWhereAvailable => {
                AttackPlacement::LeftClick
            }
            AttackOption::AlwaysRightClick => AttackPlacement::RightClick,
            AttackOption::Hidden => AttackPlacement::Hidden,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            AttackOption::DependsOnLevel => "Depends on level",
            AttackOption::AlwaysRightClick => "Right-click",
            AttackOption::LeftClickWhereAvailable => "Left-click",
            AttackOption::Hidden => "Hidden",
        }
    }

    /// The next choice, for a button that cycles through them.
    pub fn next(self) -> Self {
        match self {
            AttackOption::DependsOnLevel => AttackOption::AlwaysRightClick,
            AttackOption::AlwaysRightClick => AttackOption::LeftClickWhereAvailable,
            AttackOption::LeftClickWhereAvailable => AttackOption::Hidden,
            AttackOption::Hidden => AttackOption::DependsOnLevel,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub music_muted: bool,
    pub chat_filter: ChatFilter,
    /// Fight back when attacked while idle. On by default, as in OSRS.
    pub auto_retaliate: bool,
    /// Where "Attack" goes on monsters.
    pub npc_attack: AttackOption,
    /// Where "Attack" goes on other players.
    pub player_attack: AttackOption,
    /// Shift + left-click drops an inventory item.
    pub shift_drop: bool,
    /// Max hits get a gold-trimmed hitsplat.
    pub max_hit_trim: bool,
    /// Game messages: on, filtered (no repetitive skilling lines) or off.
    pub game_filter: GameFilter,
    /// Chat lines start with the play time they were said at.
    pub chat_timestamps: bool,
    /// A box with the opponent's name, level and Hitpoints while fighting.
    pub opponent_info: bool,
    /// The prayers the Prayer orb turns on together.
    pub quick_prayers: std::collections::BTreeSet<crate::types::Prayer>,
    /// XP drops float up the game view.
    pub xp_drops: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            music_muted: false,
            chat_filter: ChatFilter::default(),
            auto_retaliate: true,
            npc_attack: AttackOption::default(),
            player_attack: AttackOption::default(),
            shift_drop: true,
            max_hit_trim: true,
            game_filter: GameFilter::default(),
            chat_timestamps: false,
            opponent_info: true,
            quick_prayers: Default::default(),
            xp_drops: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attack_is_right_click_only_on_stronger_targets_by_default() {
        let o = AttackOption::default();
        assert_eq!(o.placement(20, 20), AttackPlacement::LeftClick);
        assert_eq!(o.placement(21, 20), AttackPlacement::RightClick);
        assert_eq!(
            AttackOption::LeftClickWhereAvailable.placement(200, 3),
            AttackPlacement::LeftClick
        );
        assert_eq!(
            AttackOption::AlwaysRightClick.placement(1, 99),
            AttackPlacement::RightClick
        );
        assert_eq!(
            AttackOption::Hidden.placement(1, 99),
            AttackPlacement::Hidden
        );
    }
}

//! How long teleports take. City teleports land a few ticks after the cast. Home Teleport is
//! a long channel that a hit or a step cancels, can't start in combat, and has a 30-minute
//! cooldown. Minigame Teleport channels the same way to a minigame of the player's choice,
//! with its own 20-minute cooldown. No teleport works past Blightlands level 20.
//! https://oldschool.runescape.wiki/w/Lumbridge_Home_Teleport
//! https://oldschool.runescape.wiki/w/Minigame_Teleport
//! https://oldschool.runescape.wiki/w/Varrock_Teleport

/// Ticks from casting a city teleport to arriving.
pub const CITY_TICKS: u32 = 3;
/// Ticks Home Teleport channels before it lands.
pub const HOME_TICKS: u32 = 24;
/// Ticks before Home Teleport can be cast again (30 minutes).
pub const HOME_COOLDOWN: u32 = 3000;
/// Ticks before Minigame Teleport can be cast again (20 minutes).
pub const MINIGAME_COOLDOWN: u32 = 2000;

/// Where Minigame Teleport can go: the Banner Clash lobby and beside the Ember Pits' mouth.
pub const MINIGAMES: [(&str, crate::types::TilePos); 2] = [
    ("Banner Clash", crate::banner_clash::LOBBY_POS),
    (
        "Ember Pits",
        crate::types::TilePos {
            x: crate::pvm::EMBER_PIT_ENTRANCE.x,
            y: crate::pvm::EMBER_PIT_ENTRANCE.y + 1,
        },
    ),
];

/// The deepest Blightlands level a teleport works from.
pub const MAX_BLIGHT_LEVEL: u32 = 20;

/// The cooldown message: "N minutes" rounded up, as the game clock shows it.
pub fn cooldown_message(ticks_left: u32) -> String {
    let minutes = (ticks_left as u64 * 600).div_ceil(60_000);
    format!(
        "You need to wait another {} minute{} to cast this spell.",
        minutes,
        if minutes == 1 { "" } else { "s" }
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cooldown_rounds_up_to_minutes() {
        assert!(cooldown_message(HOME_COOLDOWN).contains("30 minutes"));
        assert!(cooldown_message(1).contains("1 minute "));
        assert!(cooldown_message(101).contains("2 minutes"));
    }
}

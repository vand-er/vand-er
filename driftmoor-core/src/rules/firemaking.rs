//! Lighting logs: each kind needs a Firemaking level, and every few ticks the tinderbox gets
//! a chance roll (65/256 at level 1 to 513/256 at 99, so certain from 43). Once the fire is
//! lit the player steps west, or east, south or north if blocked, so fires go down in a line.
//! https://oldschool.runescape.wiki/w/Firemaking

use crate::rules::gather_chance::SuccessCurve;
use crate::types::ItemId;

/// Ticks between attempts to light the logs.
pub const ATTEMPT_TICKS: u8 = 4;

/// The chance of each attempt.
pub const LIGHT: SuccessCurve = SuccessCurve::new(65, 513);

/// Where the player steps after lighting a fire, in order of preference: west, east, south,
/// north.
pub const STEP_AWAY: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, 1), (0, -1)];

pub struct Logs {
    pub level: u32,
    pub xp: u32,
}

/// The level and XP for burning a kind of log, or None if it isn't one.
pub fn logs(id: ItemId) -> Option<Logs> {
    let (level, xp) = match id {
        ItemId::Logs => (1, 40),
        ItemId::OakLogs => (15, 60),
        ItemId::WillowLogs => (30, 90),
        _ => return None,
    };
    Some(Logs { level, xp })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oak_and_willow_need_levels() {
        assert_eq!(logs(ItemId::Logs).map(|l| l.level), Some(1));
        assert_eq!(logs(ItemId::OakLogs).map(|l| l.level), Some(15));
        assert_eq!(logs(ItemId::WillowLogs).map(|l| l.level), Some(30));
        assert!(logs(ItemId::Coins).is_none());
    }
}

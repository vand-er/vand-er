//! The Trading Post, the town whose counterpart is the Grand Exchange.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

/// The plaza and booths are still the old town's block of the original map (`old_town`,
/// not reserved); the map label and the named places in it are laid here.
pub(super) fn build(b: &mut Builder) {
    old_town(b, "Trading Post");
    // The bots trading on the plaza.
    b.anchor("Trading Post Market_Mercher's spot", t(795, 402));
    b.anchor("Trading Post doubling_money's spot", t(798, 403));
    // The clerks the game's own NPC list puts here (`GameState`).
    b.anchor("Trading Post clerk 1", t(793, 399));
    b.anchor("Trading Post clerk 2", t(799, 399));
    b.label("Trading Post", t(796, 400), L::Area);
}

//! Box-trap hunting. A laid trap waits for prey; when a sparkhopper wanders past (8 to 19
//! ticks later), it is caught on a skilling-success roll that rises with Hunter level, or
//! it gets away and the trap snaps shut empty. Either way the player checks or picks up the
//! trap from the ground.
//! https://oldschool.runescape.wiki/w/Box_trap
//! https://oldschool.runescape.wiki/w/Skilling_success_rate

use crate::rng::gen_range;
use crate::rules::gather_chance::SuccessCurve;

/// About 40% at level 1, almost always at 99.
pub const SPARKHOPPER: SuccessCurve = SuccessCurve::new(100, 250);
pub const SPARKHOPPER_XP: u32 = 95;

/// Ticks until prey passes a newly laid trap.
pub fn prey_ticks() -> u8 {
    gen_range(8, 20) as u8
}
